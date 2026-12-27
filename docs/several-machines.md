# Kubernetes, Swarm and several gateways

**One data folder has one running gateway.** WhatsApp allows one connection for each link, so a second Wigwag on the same folder is refused: it
stops with `Another Wigwag works with the data folder`, and the first one works on undisturbed. One gateway is therefore never spread over
machines, and more copies do not make it faster. A cluster still helps, because it starts the gateway on another machine when one is lost. Many
numbers are spread by running [several gateways](#many-numbers-over-several-gateways), each with its own folder and its own numbers.

## Kubernetes

```yaml
# wigwag.yaml
apiVersion: v1
kind: Service
metadata: { name: wigwag }
spec:
  selector: { app: wigwag }
  ports: [{ port: 3000 }]
---
apiVersion: apps/v1
kind: StatefulSet
metadata: { name: wigwag }
spec:
  serviceName: wigwag
  replicas: 1    # a second pod would be another gateway, without your numbers
  selector: { matchLabels: { app: wigwag } }
  template:
    metadata: { labels: { app: wigwag } }
    spec:
      enableServiceLinks: false    # their names look like settings of Wigwag
      terminationGracePeriodSeconds: 30
      securityContext:
        { runAsNonRoot: true, runAsUser: 1000, runAsGroup: 1000, fsGroup: 1000, fsGroupChangePolicy: OnRootMismatch,
          seccompProfile: { type: RuntimeDefault } }
      containers:
        - name: wigwag
          image: ghcr.io/blackshrub/wigwag:1.2.0
          env:
            - { name: WIGWAG_DATA, value: /data/wigwag }
          ports: [{ containerPort: 3000 }]
          startupProbe: { httpGet: { path: /health, port: 3000 }, periodSeconds: 2, failureThreshold: 150 }
          readinessProbe: { httpGet: { path: /health, port: 3000 } }
          livenessProbe: { httpGet: { path: /health, port: 3000 }, periodSeconds: 30, timeoutSeconds: 5 }
          securityContext: { allowPrivilegeEscalation: false, readOnlyRootFilesystem: true, capabilities: { drop: [ALL] } }
          resources: { requests: { cpu: 100m, memory: 128Mi } }
          volumeMounts: [{ name: data, mountPath: /data }]
  volumeClaimTemplates:
    - metadata: { name: data }
      spec:
        accessModes: [ReadWriteOnce]
        resources: { requests: { storage: 10Gi } }
```

```sh
kubectl apply -f wigwag.yaml
kubectl exec wigwag-0 "--" cat /data/wigwag/api-key  # the key, made at the first start
kubectl port-forward wigwag-0 3000:3000              # then sign in with it on http://localhost:3000/dashboard/
```

- **The folder is `/data/wigwag`, not `/data`.** The top of a volume belongs to root, and Wigwag needs a folder of its own that nobody else can read.
- **The volume has to follow the pod.** Disks of a cloud, Ceph and Longhorn can move to another machine, though a cloud disk usually stays in its
  zone. A `local-path` volume cannot move. Take block storage: some network folders know no locks, and there a second copy cannot be refused.
- **`/health` answers `OK`** without a key while the program works. `GET /v1/server/health` also looks at the numbers, and needs a key.
- **A login from a Secret:** no setting takes an API key, but `WIGWAG_BASIC_AUTH` takes `name:password` and may do everything. Put this under `env:`
  `- { name: WIGWAG_BASIC_AUTH, valueFrom: { secretKeyRef: { name: wigwag, key: login } } }`

**A public address:** `kubectl create ingress wigwag --rule="wa.example.com/*=wigwag:3000,tls=wa-example-com"`. Check in your ingress controller that
WebSocket passes, that answers are not held back, and that a request may have 110 MB and take some minutes. An open stream sends a sign of life at
least every 25 seconds.

**Update:** the old pod stops before the new one starts. If the new version does not start, set the old image again and delete the pod by hand.

```sh
kubectl exec -it wigwag-0 "--" wigwag backup /data    # asks for a password
kubectl set image statefulset/wigwag wigwag=ghcr.io/blackshrub/wigwag:NEW_VERSION
```

### When a machine is lost

After about five minutes Kubernetes wants to move the pod, but it cannot know whether the lost machine still runs. A StatefulSet starts no second
pod on a guess, so the pod stays in `Terminating` until one of these happens:

- The machine comes back, or its Node object is deleted. Many clouds delete it when they replace a machine. By hand it is `kubectl delete node NAME`.
- You make sure that the machine is off, and say so: `kubectl taint nodes NAME node.kubernetes.io/out-of-service=nodeshutdown:NoExecute`. Remove
  the taint when the machine is back.

Then the volume moves and the gateway starts with its numbers linked. Messages that waited in it go out, and WhatsApp delivers what arrived in the
meantime. Until then your program gets no answer and should try again. Never force the pod away while the old machine may still run.
[Kubernetes explains why](https://kubernetes.io/docs/tasks/run-application/force-delete-stateful-set-pod/).

## Docker Swarm

```yaml
# wigwag.yaml, for: docker stack deploy -c wigwag.yaml wa
services:
  wigwag:
    image: ghcr.io/blackshrub/wigwag:1.2.0
    volumes: [wigwag:/data]
    networks: [proxy]    # your proxy is in this network and reaches http://wigwag:3000
    stop_grace_period: 30s
    deploy:
      replicas: 1
      update_config: { order: stop-first }
      placement: { constraints: [node.labels.wigwag == yes] }
volumes: { wigwag: {} }
networks: { proxy: { external: true } }
```

A plain volume stays on its machine, and elsewhere Wigwag would start with an empty one. The label keeps it in place: `docker node update --label-add
wigwag=yes NAME`. If that machine is lost, the gateway waits for it. To let it move, give the volume a `driver:` whose disks can follow, and take
the `placement` line out. Swarm then starts it elsewhere by itself, also when the old machine only lost its network. Take a driver that attaches a
disk to one machine at a time. Do not add `ports:` without a firewall: Swarm opens them on every machine and ignores a `127.0.0.1:` in front.

## Many numbers over several gateways

Several gateways make sense when one machine is full, or when a restart should not stop all numbers at once. On Kubernetes, apply the same file in
another namespace: `kubectl apply -n wa2 -f wigwag.yaml`. Programs in the cluster reach it at `http://wigwag.wa2:3000`.

On your own servers, one proxy can give each gateway a path. Start them with `WIGWAG_BASE_PATH=/wa1` and `WIGWAG_BASE_PATH=/wa2`, and let the
proxy pass the path on without cutting it off. With a host name for each gateway you need no path. In Caddy:

```caddy
wa.example.com {
    reverse_proxy /wa1/* 10.0.0.11:3000
    reverse_proxy /wa2/* 10.0.0.12:3000
}
```

The gateways do not know each other. Each has its own key, webhooks and limits, and answers 404 for a number that another one holds. Your program
keeps the list of who holds what. To make it, ask each gateway:

```sh
for g in wa1 wa2; do    # the files wa1.key and wa2.key hold the keys
  curl -s https://wa.example.com/$g/v1/devices -H "Authorization: Bearer $(cat $g.key)" | jq -r ".[] | [\"$g\", .id, .jid, .state] | @tsv"
done
```

- **Name devices differently on each gateway**, such as `wa1-shop`. An event carries the name and the number of the device, but not the gateway.
- **Link a number on one gateway only.** On two it counts as two linked devices, and both report every message to you.
- **A new number** goes where there is room: `POST /v1/devices` on that gateway, and a new line in your list.
- **One place to read all of them:** each gateway can [copy into the same PostgreSQL](../README.md#a-copy-in-postgresql), with its own `WIGWAG_POSTGRES_SCHEMA`.
