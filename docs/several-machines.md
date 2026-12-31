# Several machines, Kubernetes and Swarm

| You want | Take |
| --- | --- |
| One address and one key for all numbers, spread over your machines. When one fails, the others take its numbers | [One gateway on several machines](#one-gateway-on-several-machines) |
| One server that works and one that waits for its turn | [A second server that takes over](#a-second-server-that-takes-over) |
| One gateway that the cluster starts elsewhere when its machine is lost | [Kubernetes](#kubernetes) or [Docker Swarm](#docker-swarm) |

WhatsApp allows one connection for each link, so a second WavePost on the same data folder is refused: it stops with `Another WavePost works with
the data folder`, and the first one works on undisturbed. In all three ways each number is connected in one place at a time.

## One gateway on several machines

Every machine runs WavePost with the same settings. Your program talks to any of them, with the same key, and gets the same answers.

```sh
WAVEPOST_CLUSTER=yes            # or the address of this machine in your network, such as 10.0.0.11
WAVEPOST_LISTEN=0.0.0.0:3000
WAVEPOST_S3_BUCKET=my-wavepost
WAVEPOST_S3_KEY_ID=...
WAVEPOST_S3_SECRET=...
WAVEPOST_BACKUP_PASSWORD=...    # seals what is in the bucket. Keep it somewhere else too
```

Start the first machine, then the others. They find each other in the bucket. Put a load balancer in front of port 3000 of all of them, with
`/health` as its check.

**How it works.** The numbers live in 8 shards. Each shard is a small gateway of its own, with its own folder and its own copy in the bucket, and
the machines share the shards among themselves. A request may come in at any machine, which passes it on to the shard where the number lives. Lists,
searches, statistics and live events come from all shards and are joined.

| What happens | What you notice |
| --- | --- |
| A machine joins | Some shards move to it. Requests for their numbers wait a moment |
| A machine is stopped in order | Its shards move first, and then it ends. Requests wait a moment and none is refused |
| A machine crashes or is lost | Requests for its numbers wait until the others have them, usually 35 to 45 seconds. All other numbers go on |
| The machines cannot reach each other, only the bucket | Each number still runs once, because the bucket decides. A request for a number elsewhere gets 503 `SHARD_AWAY` |

A request waits up to 60 seconds for its shard. After that it gets 503 with `Retry-After`: nothing was done, so send it again. Should a shard
move or its machine be lost while it works on a request, the answer is 502 `SHARD_LOST`. It may have been done, so repeat it only with the same
`Idempotency-Key`.

- **Port 3900 is for the machines only.** They talk to each other there without TLS and prove themselves with a token. Open it inside your own network
  and nowhere else. With `WAVEPOST_CLUSTER=10.0.0.11:4000` it is another port.
- **The number of shards stays as it was at the first start.** `WAVEPOST_CLUSTER_SHARDS` takes 1 to 99. More than one shard for each machine is needed,
  so that there is something to share. Each needs about as much memory as a small gateway.
- **A gateway you already have** becomes the first shard, with its numbers, messages and key. Start that machine first. Its numbers stay together in
  that shard, and new ones go where the fewest are. To move a number, take it with `GET /v1/devices/{device}/export` and give it back with
  `POST /v1/devices/import`.
- **Make keys under API keys in the dashboard or with `POST /v1/keys`.** Keys that two other routes made in 1.4.0 may have
  stopped working in a cluster: `POST /instance/create` of Evolution API with a `token`, and `POST /devices/{device_id}/access-key` of GOWA. Since
  1.5.0 they stay. Make those keys once more.
- **Settings and updates** belong to each machine. Change one machine after the other: its numbers are on the others meanwhile.
- **A crash can lose** what a [second server](#a-second-server-that-takes-over) can lose, for the numbers of that machine only.
- **Plugins** run in every shard and keep what they store there, so one plugin does not see the numbers of another shard.

## Kubernetes

```yaml
# wavepost.yaml
apiVersion: v1
kind: Service
metadata: { name: wavepost }
spec:
  selector: { app: wavepost }
  ports: [{ port: 3000 }]
---
apiVersion: apps/v1
kind: StatefulSet
metadata: { name: wavepost }
spec:
  serviceName: wavepost
  replicas: 1    # a second pod would be another gateway, without your numbers
  selector: { matchLabels: { app: wavepost } }
  template:
    metadata: { labels: { app: wavepost } }
    spec:
      enableServiceLinks: false    # their names look like settings of WavePost
      terminationGracePeriodSeconds: 30
      securityContext:
        { runAsNonRoot: true, runAsUser: 1000, runAsGroup: 1000, fsGroup: 1000, fsGroupChangePolicy: OnRootMismatch,
          seccompProfile: { type: RuntimeDefault } }
      containers:
        - name: wavepost
          image: ghcr.io/blackshrub/wavepost:1.6.0
          env:
            - { name: WAVEPOST_DATA, value: /data/wavepost }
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
kubectl apply -f wavepost.yaml
kubectl exec wavepost-0 "--" cat /data/wavepost/api-key  # the key, made at the first start
kubectl port-forward wavepost-0 3000:3000              # then sign in with it on http://localhost:3000/dashboard/
```

- **The folder is `/data/wavepost`, not `/data`.** The top of a volume belongs to root, and WavePost needs a folder of its own that nobody else can read.
- **The volume has to follow the pod.** Disks of a cloud, Ceph and Longhorn can move to another machine, though a cloud disk usually stays in its
  zone. A `local-path` volume cannot move. Take block storage: some network folders know no locks, and there a second copy cannot be refused.
- **`/health` answers `OK`** without a key while the program works. `GET /v1/server/health` also looks at the numbers, and needs a key.
- **A login from a Secret:** no setting takes an API key, but `WAVEPOST_BASIC_AUTH` takes `name:password` and may do everything. Put this under `env:`
  `- { name: WAVEPOST_BASIC_AUTH, valueFrom: { secretKeyRef: { name: wavepost, key: login } } }`

**A public address:** `kubectl create ingress wavepost --rule="wa.example.com/*=wavepost:3000,tls=wa-example-com"`. Check in your ingress controller that
WebSocket passes, that answers are not held back, and that a request may have 110 MB and take some minutes. An open stream sends a sign of life at
least every 25 seconds.

**Update:** the old pod stops before the new one starts. If the new version does not start, set the old image again and delete the pod by hand.

```sh
kubectl exec -it wavepost-0 "--" wavepost backup /data    # asks for a password
kubectl set image statefulset/wavepost wavepost=ghcr.io/blackshrub/wavepost:NEW_VERSION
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
# wavepost.yaml, for: docker stack deploy -c wavepost.yaml wa
services:
  wavepost:
    image: ghcr.io/blackshrub/wavepost:1.6.0
    volumes: [wavepost:/data]
    networks: [proxy]    # your proxy is in this network and reaches http://wavepost:3000
    stop_grace_period: 30s
    deploy:
      replicas: 1
      update_config: { order: stop-first }
      placement: { constraints: [node.labels.wavepost == yes] }
volumes: { wavepost: {} }
networks: { proxy: { external: true } }
```

A plain volume stays on its machine, and elsewhere WavePost would start with an empty one. The label keeps it in place: `docker node update --label-add
wavepost=yes NAME`. If that machine is lost, the gateway waits for it. To let it move, give the volume a `driver:` whose disks can follow, and take
the `placement` line out. Swarm then starts it elsewhere by itself, also when the old machine only lost its network. Take a driver that attaches a
disk to one machine at a time. Do not add `ports:` without a firewall: Swarm opens them on every machine and ignores a `127.0.0.1:` in front.

## A second server that takes over

Two servers share a bucket. The first one runs. The second one waits. If the first server is lost, the second starts with the numbers,
messages and API key in the last completed copy. Numbers in that copy stay linked. Recent changes can still be on the first server alone.
When you plan a move, stop the first server normally so it can finish the last copy. Keep the original disk until you have checked the new server.

Give both the same settings:

```sh
WAVEPOST_STANDBY=yes
WAVEPOST_S3_BUCKET=my-wavepost
WAVEPOST_S3_KEY_ID=...
WAVEPOST_S3_SECRET=...
WAVEPOST_BACKUP_PASSWORD=...    # seals the copy. Keep it somewhere else too
```

Start one, then the other. The second one says that it waits and opens no port, so a load balancer sends everything to the first. `wavepost health`
fails on it for the same reason: use that as a readiness probe, not as one that restarts the container.

| What happens | The other server starts |
| --- | --- |
| The first one is stopped in order | After about 5 seconds. The last changes are in the copy |
| The first one crashes, or its machine is lost | After about 35 seconds, and as long as it takes to fetch the copy |
| The first one crashes and is started again at once | It does not. The first one waits about 35 seconds as well, and either of the two goes on |
| The first one loses its way to the bucket | The first one stops after 20 seconds, before its time ends. The other one starts after about 35 |

**Never two at once.** A small file in the bucket says who runs, for 30 seconds at a time. Every write to it holds only when nobody wrote in
between, so the bucket has to know conditional writes (`If-Match` and `If-None-Match`). Amazon S3, Cloudflare R2 and MinIO do. WavePost tries it at
the start and refuses a bucket that ignores them. The clocks of the servers may differ. While the bucket cannot be reached, no server runs for
longer than those 20 seconds, so its uptime is a limit of yours.

**What is in the bucket.** Your keys, messages and settings, sealed with the password, under `takeover/`. Only the file that says who runs is
readable, and it has no number and no secret. Files of messages are in the same bucket already, as they are with `WAVEPOST_S3_BUCKET` alone, and
those are not sealed. Every 5 seconds the parts that changed go up, the keys first. A gateway where nothing happens sends only its sign of life. After
a start the whole database goes up once. A large one is copied less often, so that copying takes at most a twentieth of the time.

**What happens if the machine and its disk are lost?** The next server has the last completed copy.
The gap is usually 5 to 10 seconds and can be longer if the database is large or the bucket was offline.
When the previous server did not finish a final copy, look for `The last copy may be missing recent messages`
in the new server's log. The age of the copy includes the time it took to take over.

- Messages that arrived then may be missing. WhatsApp does not send again what the lost server had confirmed. They are still on the phone.
- A send you queued after the last copy can be missing even if the API returned an ID. Its idempotency key
  can be missing too. Check the conversation and your delivery records before sending again.
- A message that was on its way out is marked `RESTORED` and not sent by itself, because it may have gone out. The same happens after
  `wavepost restore`.
- WavePost skips missed schedules, pauses active blasts and stops overdue follow-ups for the people affected.
  Review pending bot conversations before replying. A clean handoff keeps pending work.
- The keys are a few seconds old. So every chat starts with new keys for sending, or the phones would drop messages as repeats. A message that somebody
  sent under a key from those last seconds may not open at first. WavePost then asks for it again.
- A file that had not reached the bucket yet is gone.

**A server that comes back** waits like any other. When its turn comes and the copy is newer, it takes the copy and moves its old files into a folder
`replaced-<time>-<term>.wavepost` beside them. Keep that folder until you have checked recent messages
against your delivery records. WavePost leaves it in place. A folder that is newer than the copy stays.

## Many numbers over several gateways

[One gateway on several machines](#one-gateway-on-several-machines) needs none of this. Gateways that know nothing of each other make sense when
each belongs to somebody else, or when there is no bucket. On Kubernetes, apply the same file in
another namespace: `kubectl apply -n wa2 -f wavepost.yaml`. Programs in the cluster reach it at `http://wavepost.wa2:3000`.

On your own servers, one proxy can give each gateway a path. Start them with `WAVEPOST_BASE_PATH=/wa1` and `WAVEPOST_BASE_PATH=/wa2`, and let the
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
- **One place to read all of them:** each gateway can [copy into the same PostgreSQL](settings.md#a-copy-in-postgresql-or-mysql), with its own `WAVEPOST_POSTGRES_SCHEMA`.
