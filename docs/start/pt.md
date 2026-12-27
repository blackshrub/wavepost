# Primeiros passos com o WavePost

O WavePost é um gateway de WhatsApp que roda no seu próprio servidor: um só programa com uma pasta de dados, sem banco de dados separado.
Seu sistema envia e recebe mensagens por uma API REST e webhooks, e dá para acompanhar cada mensagem até alguém ler.

## Teste sem celular

Com `--demo`, o WhatsApp por trás é simulado. Nenhuma mensagem sai do seu computador.

```sh
docker run -d --name wavepost -p 127.0.0.1:3000:3000 -v wavepost:/data -e WAVEPOST_LANGUAGE=pt ghcr.io/blackshrub/wavepost --demo
docker logs wavepost
```

O log mostra um link que abre o painel. Ele funciona uma única vez e vale por uma hora. Clique em **Conectar um número**, escreva `loja` em **Nome**
e clique em **Continuar**. O celular simulado escaneia o código sozinho, então você já pode [enviar uma mensagem](#envie-a-primeira-mensagem).
O número `6281200000001` lê e responde. Um número terminado em 463 mostra como fica uma mensagem recusada.

Terminou o teste? Apague tudo para liberar a porta 3000: `docker rm -f wavepost && docker volume rm wavepost`

## Rode com Docker

```sh
curl -fO https://raw.githubusercontent.com/blackshrub/wavepost/main/compose.yaml
docker compose up -d
docker compose logs wavepost
```

Abra o link do log. Depois disso, você entra com a chave de API, que aparece com `docker compose exec wavepost cat /data/api-key`.

A porta 3000 só abre a partir do próprio servidor. No seu notebook, rode antes `ssh -L 3000:127.0.0.1:3000 usuario@servidor` e então abra o link.
Para um endereço público com HTTPS, veja os [exemplos com Caddy, nginx e Traefik](../install.md#behind-a-proxy).

Todos os dados ficam no volume `wavepost`. Se você apagar o volume, vai precisar escanear o código de novo.

## Conecte um número de verdade

1. No painel, clique em **Conectar um número**, escolha **Um celular com WhatsApp**, escreva `loja` em **Nome** e clique em **Continuar**.
2. No celular, abra o WhatsApp, entre em **Dispositivos conectados** e toque em **Conectar dispositivo**.
3. Escaneie o código da tela. Se não der para usar a câmera, clique em **Digitar um código**.

O nome `loja` faz parte de todos os endereços da API. Comece com um número que você possa perder: o WhatsApp pode restringir quem manda
mensagem para muita gente que nunca escreveu para esse número.

## Envie a primeira mensagem

```sh
B=http://localhost:3000/v1
KEY=$(docker compose exec wavepost cat /data/api-key)    # no teste com --demo: docker exec wavepost cat /data/api-key

curl -X POST $B/devices/loja/messages/text -H "Authorization: Bearer $KEY" -H 'Content-Type: application/json' \
  -d '{"to": "6281200000001", "text": "Seu pedido está pronto.", "wait_seconds": 5}'
```

Escreva o número com o código do país. Na resposta, `state` vira `accepted` quando o WhatsApp aceita a mensagem, e depois `delivered` e `read`.
Se der errado, aparece `failed`, com o motivo em `error`.

## Receba mensagens com um webhook

Cadastre uma vez o endereço do seu programa, e toda mensagem recebida vai para lá:

```sh
curl -X POST $B/webhooks -H "Authorization: Bearer $KEY" -H 'Content-Type: application/json' \
  -d '{"url": "https://example.com/hook", "events": ["message"], "secret": "um segredo bem longo"}'
```

Em [Primeiros passos](../first-steps.md#receive-messages) há um receptor pronto em Node.js e outro em Python, que também conferem a assinatura de cada evento.
Responda primeiro e processe depois: um receptor que leva mais de 15 segundos recebe o mesmo evento outra vez. Dentro do Docker, `localhost` é o
próprio contêiner, então use um endereço que o contêiner alcance. Ainda não tem um endereço público? Veja as mensagens chegando no terminal:

```sh
curl -N "$B/events?device=loja&events=message" -H "Authorization: Bearer $KEY"
```

## O painel em português

Abra o menu com o seu nome, escolha **Idioma** e depois português. Para valer para todo mundo, coloque isto abaixo de `wavepost:` no `compose.yaml` e
rode `docker compose up -d` de novo:

```yaml
    environment:
      WAVEPOST_LANGUAGE: pt
```

## Atualize

```sh
docker compose exec wavepost wavepost backup /data    # pede uma senha de 12 caracteres ou mais
docker compose pull && docker compose up -d
```

Seus números continuam conectados. As mensagens que chegarem nesse intervalo são entregues quando o WavePost voltar.

## Continue lendo

As outras páginas estão em inglês:

- [Primeiros passos](../first-steps.md): enviar imagem e PDF, usar um segundo número, buscar mensagens
- [Instalação](../install.md): painéis de hospedagem, HTTPS, proxy, sem Docker
- [Eventos](../events.md): o que o seu webhook recebe, campo por campo
- [Cuide do seu número](../keep-your-number.md): o que faz o WhatsApp restringir um número e o que fazer depois
- [Todos os recursos e configurações](../../README.md)
