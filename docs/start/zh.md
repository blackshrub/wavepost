# WavePost 快速上手

WavePost 是运行在你自己服务器上的 WhatsApp 网关：一个程序加一个数据文件夹，不需要另外安装数据库。
你的应用通过 REST API 和 webhook 收发消息，每条消息的状态都可以一直跟踪到对方已读。

## 不用手机，先试一试

加上 `--demo` 后，背后是一个模拟的 WhatsApp，任何消息都不会离开你的电脑。

```sh
docker run -d --name wavepost -p 127.0.0.1:3000:3000 -v wavepost:/data -e WAVEPOST_LANGUAGE=zh ghcr.io/blackshrub/wavepost --demo
docker logs wavepost
```

日志里有一个打开控制台的链接，一小时内有效，只能用一次。点击**关联号码**，在**名称**中填写 `shop`，再点击**继续**。
模拟手机会自动扫码，接着就可以[发送消息](#发送第一条消息)。号码 `6281200000001` 会阅读并回复；发给以 463 结尾的号码，可以看到消息被拒绝时的样子。

试完以后全部删除，把 3000 端口空出来：`docker rm -f wavepost && docker volume rm wavepost`

## 用 Docker 运行

```sh
curl -fO https://raw.githubusercontent.com/blackshrub/wavepost/main/compose.yaml
docker compose up -d
docker compose logs wavepost
```

打开日志里的链接。以后用 API 密钥登录，运行 `docker compose exec wavepost cat /data/api-key` 可以查看密钥。

3000 端口只能从服务器本机访问。如果你用的是自己的电脑，先运行 `ssh -L 3000:127.0.0.1:3000 user@server`，再打开链接。
需要带 HTTPS 的公网地址时，请参考 [Caddy、nginx 和 Traefik 的示例](../install.md#behind-a-proxy)。

所有数据都在 `wavepost` 卷里。删除这个卷之后，需要重新扫码。

## 关联真实号码

1. 在控制台点击**关联号码**，选择**装有 WhatsApp 的手机**，在**名称**中填写 `shop`，再点击**继续**。
2. 在手机上打开 WhatsApp，进入**已关联的设备**，点按**关联设备**。
3. 扫描屏幕上的二维码。如果摄像头不方便使用，点击**改为输入代码**。

`shop` 这个名称会出现在每个 API 地址里。建议先用一个丢了也没关系的号码：如果大量发消息给从未联系过你的人，WhatsApp 可能会限制这个号码。

## 发送第一条消息

```sh
B=http://localhost:3000/v1
KEY=$(docker compose exec wavepost cat /data/api-key)    # 用 --demo 试用时：docker exec wavepost cat /data/api-key

curl -X POST $B/devices/shop/messages/text -H "Authorization: Bearer $KEY" -H 'Content-Type: application/json' \
  -d '{"to": "6281200000001", "text": "你的订单已经准备好了。", "wait_seconds": 5}'
```

号码要带国家代码。WhatsApp 接受消息后，返回结果中的 `state` 变为 `accepted`，之后依次变为 `delivered` 和 `read`。
发送失败时是 `failed`，原因写在 `error` 里。

## 用 webhook 接收消息

把你的程序地址登记一次，之后收到的每条消息都会发到那里：

```sh
curl -X POST $B/webhooks -H "Authorization: Bearer $KEY" -H 'Content-Type: application/json' \
  -d '{"url": "https://example.com/hook", "events": ["message"], "secret": "a long secret"}'
```

[入门步骤](../first-steps.md#receive-messages)里有现成的 Node.js 和 Python 接收程序，都会校验每个事件的签名。
先应答，再处理：超过 15 秒没有应答，同一个事件会再发一次。在 Docker 里，`localhost` 指的是容器自己，所以请填写容器能访问到的地址。
还没有公网地址？可以直接在终端里查看收到的消息：

```sh
curl -N "$B/events?device=shop&events=message" -H "Authorization: Bearer $KEY"
```

## 把控制台设为中文

打开显示你名字的菜单，点击**语言**，选择中文。如果想让所有人都看到中文，在 `compose.yaml` 的 `wavepost:` 下面加上这两行，再运行一次 `docker compose up -d`：

```yaml
    environment:
      WAVEPOST_LANGUAGE: zh
```

## 更新

```sh
docker compose exec wavepost wavepost backup /data    # 会要求输入密码，至少 12 个字符
docker compose pull && docker compose up -d
```

号码保持关联。更新期间收到的消息，会在 WavePost 重新启动后送达。

## 继续阅读

其他页面都是英文的：

- [入门步骤](../first-steps.md)：发送图片和 PDF、使用第二个号码、搜索消息
- [安装](../install.md)：主机面板、HTTPS、代理、不用 Docker 的安装方式
- [事件](../events.md)：webhook 收到的每个字段
- [保护你的号码](../keep-your-number.md)：号码为什么会被限制，以及被限制后怎么办
- [全部功能和设置](../../README.md)
