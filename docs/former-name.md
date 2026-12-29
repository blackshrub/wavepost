# From Wigwag to WavePost<!-- former-name -->

Up to version 1.2 the program was called Wigwag. WavePost goes on with the same data folder, and nobody scans a code again. <!-- former-name -->
Version 1.2 has no button for updates, so this one goes by hand. In your `compose.yaml` only the image changes:

```diff
-    image: ghcr.io/blackshrub/wigwag:1.2.0
+    image: ghcr.io/blackshrub/wavepost:latest
```

Then run `docker compose pull && docker compose up -d`.

**Keep the old names of the volume and the folder.** The new `compose.yaml` on GitHub calls the volume `wavepost`. A copy of it would start with an
empty folder, without your numbers. The old volume is still there then: put its name back and start again.

- With `docker run`, keep `-v wigwag:/data` and exchange the image. <!-- former-name -->
- In Kubernetes, keep the name of the StatefulSet, its volume and the path in `WIGWAG_DATA`, and exchange the image. The names and the folder <!-- former-name -->
  `/data/wavepost` in [our example](several-machines.md#kubernetes) are for a new gateway.
- Without Docker, put the new program in the place of the old one, or change its path in the service. Leave the data folder and `StateDirectory`
  as they are.

This goes on by itself:

- **Settings.** `WIGWAG_X` counts when `WAVEPOST_X` is not set, and the log names the old ones in use. Version 1.2 knows only the old names, <!-- former-name -->
  so rename them when you are sure that you will not go back.
- **Data.** The database keeps the name `wigwag.db`, and version 1.2.0 can still open the folder. A backup of 1.2 can be restored into a new folder. <!-- former-name -->
- **The image.** `ghcr.io/blackshrub/wigwag` gets every version of 1.x too, with the same tags. Inside, the program has both names, so <!-- former-name -->
  `docker exec -it NAME wigwag backup /data` still works. <!-- former-name -->
- **Your programs.** Keys that begin with `wigwag_` stay good. Answers carry `X-Wigwag-Version` beside `X-WavePost-Version`, and a WebSocket <!-- former-name -->
  takes the word `wigwag` as well as `wavepost`. <!-- former-name -->
- **The copy in PostgreSQL.** One in the schema `wigwag` goes on there. A new one goes to `wavepost`. <!-- former-name -->
- **Webhooks to a queue.** One that names no exchange, topic, subject or channel keeps `wigwag`. A new one gets `wavepost`. <!-- former-name -->

This is for you to do:

- **Dashboard.** Sign in once more.
- **Metrics.** Their names begin with `wavepost_` instead of `wigwag_`. Change them in the dashboards of Grafana and in your alerts. <!-- former-name -->
- **n8n.** Install `n8n-nodes-wavepost` and make a credential for it with the same address and key. Turn the workflow off and download it. In the
  file, replace `n8n-nodes-wigwag.wigwag` with `n8n-nodes-wavepost.wavepost`, which also changes the trigger. Import it as a new workflow, choose the <!-- former-name -->
  new credential in each of these nodes and turn the workflow on. The old package goes on working, so there is no hurry.
