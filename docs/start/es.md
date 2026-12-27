# Primeros pasos con WavePost

WavePost es una pasarela de WhatsApp que corre en tu propio servidor: un solo programa con una carpeta de datos, sin base de datos aparte.
Tu aplicación envía y recibe mensajes por una API REST y webhooks, y puedes seguir cada mensaje hasta que alguien lo lee.

## Pruébalo sin teléfono

Con `--demo`, detrás hay un WhatsApp simulado. Ningún mensaje sale de tu equipo.

```sh
docker run -d --name wavepost -p 127.0.0.1:3000:3000 -v wavepost:/data -e WAVEPOST_LANGUAGE=es ghcr.io/blackshrub/wavepost --demo
docker logs wavepost
```

En el registro aparece un enlace que abre el panel. Sirve una sola vez y caduca en una hora. Pulsa **Vincular un número**, escribe `tienda` en
**Nombre** y pulsa **Continuar**. El teléfono simulado escanea el código por su cuenta, así que ya puedes [enviar un mensaje](#envía-el-primer-mensaje).
El número `6281200000001` lee y contesta. Uno que termine en 463 te enseña cómo se ve un mensaje rechazado.

¿Terminaste de probar? Bórralo todo para liberar el puerto 3000: `docker rm -f wavepost && docker volume rm wavepost`

## Instálalo con Docker

```sh
curl -fO https://raw.githubusercontent.com/blackshrub/wavepost/main/compose.yaml
docker compose up -d
docker compose logs wavepost
```

Abre el enlace del registro. Las siguientes veces entras con la clave de API, que muestra `docker compose exec wavepost cat /data/api-key`.

El puerto 3000 solo se abre desde el propio servidor. Desde tu portátil, ejecuta antes `ssh -L 3000:127.0.0.1:3000 usuario@servidor` y luego abre
el enlace. Para una dirección pública con HTTPS tienes [ejemplos con Caddy, nginx y Traefik](../install.md#behind-a-proxy).

Todos los datos están en el volumen `wavepost`. Si lo borras, tendrás que volver a escanear el código.

## Vincula un número real

1. En el panel, pulsa **Vincular un número**, elige **Un teléfono con WhatsApp**, escribe `tienda` en **Nombre** y pulsa **Continuar**.
2. En el teléfono, abre WhatsApp, entra en **Dispositivos vinculados** y toca **Vincular un dispositivo**.
3. Escanea el código de la pantalla. Si no puedes usar la cámara, pulsa **Escribir un código**.

El nombre `tienda` forma parte de todas las direcciones de la API. Empieza con un número que puedas perder: WhatsApp puede restringir los que
escriben a mucha gente que nunca les ha escrito.

## Envía el primer mensaje

```sh
B=http://localhost:3000/v1
KEY=$(docker compose exec wavepost cat /data/api-key)    # si pruebas con --demo: docker exec wavepost cat /data/api-key

curl -X POST $B/devices/tienda/messages/text -H "Authorization: Bearer $KEY" -H 'Content-Type: application/json' \
  -d '{"to": "6281200000001", "text": "Tu pedido está listo.", "wait_seconds": 5}'
```

Escribe el número con el código del país. En la respuesta, `state` pasa a `accepted` cuando WhatsApp acepta el mensaje, y después a `delivered` y
`read`. Si algo falla, dice `failed` y el motivo está en `error`.

## Recibe mensajes con un webhook

Registra una vez la dirección de tu programa y todos los mensajes que lleguen irán allí:

```sh
curl -X POST $B/webhooks -H "Authorization: Bearer $KEY" -H 'Content-Type: application/json' \
  -d '{"url": "https://example.com/hook", "events": ["message"], "secret": "un secreto largo"}'
```

En [Primeros pasos](../first-steps.md#receive-messages) hay un receptor listo en Node.js y otro en Python, que también comprueban la firma de cada evento.
Responde primero y trabaja después: si el receptor tarda más de 15 segundos, recibe el mismo evento otra vez. Dentro de Docker, `localhost` es el
propio contenedor, así que usa una dirección a la que el contenedor pueda llegar. ¿Aún no tienes una dirección pública? Mira los mensajes en la terminal:

```sh
curl -N "$B/events?device=tienda&events=message" -H "Authorization: Bearer $KEY"
```

## El panel en español

Abre el menú con tu nombre, elige **Idioma** y luego español. Para que todos lo vean así, añade esto debajo de `wavepost:` en `compose.yaml` y vuelve
a ejecutar `docker compose up -d`:

```yaml
    environment:
      WAVEPOST_LANGUAGE: es
```

## Actualiza

```sh
docker compose exec wavepost wavepost backup /data    # pide una contraseña de 12 caracteres o más
docker compose pull && docker compose up -d
```

Tus números siguen vinculados. Los mensajes que lleguen mientras tanto se entregan cuando WavePost vuelve a arrancar.

## Sigue leyendo

Las demás páginas están en inglés:

- [Primeros pasos](../first-steps.md): enviar una imagen o un PDF, usar un segundo número, buscar mensajes
- [Instalación](../install.md): paneles de hosting, HTTPS, proxy, sin Docker
- [Eventos](../events.md): qué recibe tu webhook, campo por campo
- [Cuida tu número](../keep-your-number.md): por qué WhatsApp restringe un número y qué hacer entonces
- [Todas las funciones y ajustes](../../README.md)
