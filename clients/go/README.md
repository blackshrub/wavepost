# WavePost for Go

Every operation of the gateway as a method, with the types of what goes in and what comes back. It needs Go 1.19 or later and no
other package.

## Install

The module is not published yet. Point your program at the folder of this repository:

```sh
go mod edit -require github.com/blackshrub/wavepost/clients/go@v0.0.0 -replace github.com/blackshrub/wavepost/clients/go=$HOME/wavepost/clients/go
```

You also need a running gateway, its key, and a linked number, here `shop`. [First steps](../../docs/first-steps.md) shows all three. With `--demo`
the examples work without a phone.

## Send a message

```go
package main

import (
	"context"
	"fmt"
	"log"
	"os"

	wavepost "github.com/blackshrub/wavepost/clients/go"
)

func main() {
	client := wavepost.New("http://localhost:3000", os.Getenv("WAVEPOST_KEY"))

	message, err := client.Messages.SendText(context.Background(), wavepost.MessagesSendText{Device: "shop", To: "6281200000001", Text: "Hello"})
	if err != nil {
		log.Fatal(err)
	}
	fmt.Println(message.ID, message.State)
}
```

The groups and names are those of the API: `messages_send_text` is `client.Messages.SendText`, and what it takes is `wavepost.MessagesSendText`. An
optional field is a pointer: `Caption: wavepost.Ptr("For you")`. A field you leave out keeps its value, and the option `wavepost.Clear("hours")` empties a
setting. A message of any kind, as in `client.Messages.Send`, is one struct with the fields of every kind, and `Type` says which one it is.

Give a `wavepost.Media` with a `Path` or `Bytes` wherever a file is asked for, also inside a list: `File: wavepost.Media{Path: "offer.pdf"}`. Methods that
answer with a file, such as `Messages.File`, return an open `*http.Response`. Close its `Body` when you are done.

The option `wavepost.IdempotencyKey("order-1042")` makes a repeated request send the message once.

## Receive messages

`Follow` stays open and needs no public address. After a lost connection it goes on where it stopped:

```go
package main

import (
	"context"
	"fmt"
	"log"
	"os"

	wavepost "github.com/blackshrub/wavepost/clients/go"
)

func main() {
	client := wavepost.New("http://localhost:3000", os.Getenv("WAVEPOST_KEY"))

	options := wavepost.FollowOptions{Device: "shop", Events: []string{"message"}}
	log.Fatal(client.Follow(context.Background(), options, func(event wavepost.Event) error {
		if message, ok := event.Data.(*wavepost.MessagePayload); ok && message.Body != nil {
			fmt.Println(message.From, *message.Body)
		}
		return nil
	}))
}
```

`Follow` ends when your function returns an error or the context is cancelled. Keep the `ID` of the last event you handled and give it as `After` when your program starts again.

With a [webhook](../../README.md#webhooks) the gateway calls you. `ReadWebhook` returns the event, or an error when the signature is wrong or older than
five minutes. It needs the body as it arrived, before anything parsed it:

```go
package main

import (
	"fmt"
	"io"
	"log"
	"net/http"

	wavepost "github.com/blackshrub/wavepost/clients/go"
)

func main() {
	log.Fatal(http.ListenAndServe(":8080", http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		body, err := io.ReadAll(r.Body)
		if err != nil {
			return
		}
		event, err := wavepost.ReadWebhook(body, r.Header, "a long secret")
		if err != nil {
			w.WriteHeader(http.StatusUnauthorized)
			return
		}
		if message, ok := event.Payload.(*wavepost.MessagePayload); ok && message.Body != nil {
			fmt.Println(message.From, *message.Body)
		}
	})))
}
```

## Errors

```go
package main

import (
	"context"
	"errors"
	"fmt"
	"os"

	wavepost "github.com/blackshrub/wavepost/clients/go"
)

func main() {
	client := wavepost.New("http://localhost:3000", os.Getenv("WAVEPOST_KEY"))

	_, err := client.Chats.List(context.Background(), wavepost.ChatsList{Device: "none"})
	var refused *wavepost.Error
	if errors.As(err, &refused) {
		fmt.Println(refused.Status, refused.Code, refused.Message) // 404 DEVICE_NOT_FOUND ...
	}
}
```

No answer at all is an error of `net/http`. The gateway gets 120 seconds to begin its answer. A context with a deadline makes that shorter, and
`client.HTTP` takes an `http.Client` of your own.

## Change it

`api.go` and `types.go` are made from the description of a running gateway: `node clients/make.mjs http://localhost:3000`.
`clients/try.sh PROGRAM` tests this client and the others.
