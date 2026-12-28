# WuzAPI (commit a44a408), read from the source

The shapes in contract.json come from handlers.go, handlers_client.go and db.go, and those of groups, pictures and contacts from the types of whatsmeow. `s` is text, `i` a whole number, `b` true or false, `o` an object, `any` anything. A name with `?` may be missing.

- A user sends its token in the header `token` or as `?token=` (routes.go). The admin sends `Authorization` with the bare token.
- An answer is `{"code":200,"data":...,"success":true}`, an error `{"code":400,"error":"...","success":false}`. No or a wrong token: 401 `unauthorized`. No connection: 500 `no session`.
- Go reads the names of fields without regard to capitals.
- A webhook is a form with `instanceName`, `jsonData` and `userID`, or JSON with `WEBHOOK_FORMAT=json`. `x-hmac-signature` is SHA-256 in hex over the body as sent.
