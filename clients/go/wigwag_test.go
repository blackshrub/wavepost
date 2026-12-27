// Runs against a practice gateway: clients/try.sh starts one and sets WIGWAG_URL and WIGWAG_KEY.
package wigwag_test

import (
	"context"
	"errors"
	"fmt"
	"io"
	"net/http"
	"net/http/httptest"
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"testing"
	"time"

	wigwag "github.com/blackshrub/wigwag/clients/go"
)

const device, to = "go", "6281200000001"

var (
	ctx    = context.Background()
	client = wigwag.New(os.Getenv("WIGWAG_URL"), os.Getenv("WIGWAG_KEY"))
	done   = errors.New("done")
)

func must[T any](value T, err error) T {
	if err != nil {
		panic(err)
	}
	return value
}

func until(right func() bool) {
	for end := time.Now().Add(20 * time.Second); !right(); time.Sleep(100 * time.Millisecond) {
		if time.Now().After(end) {
			panic("waited 20 seconds")
		}
	}
}

func send(text string) wigwag.MessagesSendText {
	return wigwag.MessagesSendText{Device: device, To: to, Text: text}
}

func TestMain(m *testing.M) {
	must(client.Devices.Create(ctx, wigwag.DevicesCreate{ID: wigwag.Ptr(device)}))
	must(client.Devices.QR(ctx, wigwag.DevicesQR{Device: device}))
	until(func() bool {
		return must(client.Devices.Get(ctx, wigwag.DevicesGet{Device: device})).State == "logged_in"
	})
	os.Exit(m.Run())
}

func TestATextIsSentOnceAndRead(t *testing.T) {
	first := must(client.Messages.SendText(ctx, send("Hello"), wigwag.IdempotencyKey("order-1")))
	again := must(client.Messages.SendText(ctx, send("Hello"), wigwag.IdempotencyKey("order-1")))
	if first.ID == "" || first.ID != again.ID {
		t.Fatal(first.ID, again.ID)
	}
	until(func() bool {
		state := must(client.Messages.Get(ctx, wigwag.MessagesGet{Device: device, ID: first.ID})).State
		return state == "delivered" || state == "read"
	})
	for _, chat := range must(client.Chats.List(ctx, wigwag.ChatsList{Device: device, Limit: wigwag.Ptr[int64](5)})).Chats {
		if chat.ID == to+"@s.whatsapp.net" {
			return
		}
	}
	t.Fatal("the chat is not in the list")
}

func TestAnyKindOfMessage(t *testing.T) {
	sent := must(client.Messages.Send(ctx, wigwag.MessagesSend{Device: device, Type: "text", To: to, Text: wigwag.Ptr("Any")}))
	if sent.Kind != "text" {
		t.Fatal(sent.Kind)
	}
}

func TestAFileArrivesAsItWasSent(t *testing.T) {
	offer := wigwag.Media{Path: filepath.Join(t.TempDir(), "offer.txt")}
	if err := os.WriteFile(offer.Path, []byte("The offer"), 0o600); err != nil {
		t.Fatal(err)
	}
	for _, file := range []wigwag.Media{offer, {Bytes: []byte("The offer")}} {
		sent := must(client.Messages.SendDocument(ctx, wigwag.MessagesSendDocument{Device: device, To: to, File: file, Caption: wigwag.Ptr("For you")}))
		answer := must(client.Messages.File(ctx, wigwag.MessagesFile{Device: device, ID: sent.ID}))
		came := string(must(io.ReadAll(answer.Body)))
		answer.Body.Close()
		if sent.Kind != "document" || came != "The offer" {
			t.Fatal(sent.Kind, came)
		}
		if size := must(client.Media.Upload(ctx, wigwag.Upload{File: file})).Size; size != 9 {
			t.Fatal(size)
		}
	}
}

func TestAnErrorHasItsStatusAndCode(t *testing.T) {
	var refused *wigwag.Error
	_, err := client.Chats.List(ctx, wigwag.ChatsList{Device: "none"})
	if !errors.As(err, &refused) || refused.Status != 404 || refused.Code != "DEVICE_NOT_FOUND" {
		t.Fatal(err)
	}
	err = wigwag.New(os.Getenv("WIGWAG_URL"), "wrong").Follow(ctx, wigwag.FollowOptions{}, func(wigwag.Event) error { return done })
	if !errors.As(err, &refused) || refused.Status != 401 || refused.Code != "UNKNOWN_KEY" {
		t.Fatal(err)
	}
}

func TestLiveEventsArrive(t *testing.T) {
	time.AfterFunc(300*time.Millisecond, func() { must(client.Messages.SendText(ctx, send("Live"))) })
	err := client.Follow(ctx, wigwag.FollowOptions{Device: device, Events: []string{"message"}}, func(event wigwag.Event) error {
		message := event.Data.(*wigwag.MessagePayload)
		if message.Body == nil || !strings.HasPrefix(*message.Body, "I read: ") {
			t.Error(message.Body)
		}
		return done
	})
	if err != done {
		t.Fatal(err)
	}
}

func TestALostStreamGoesOnAfterTheLastEvent(t *testing.T) {
	var asked []string
	server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		asked = append(asked, r.URL.String())
		fmt.Fprintf(w, ": ready\n\ndata: {\"id\": %d, \"event\": \"message\", \"data\": {}}\n\n", len(asked))
	}))
	defer server.Close()
	var ids []int64
	err := wigwag.New(server.URL, "key").Follow(ctx, wigwag.FollowOptions{Events: []string{"message", "call.*"}}, func(event wigwag.Event) error {
		if ids = append(ids, *event.ID); len(ids) == 2 {
			return done
		}
		return nil
	})
	want := []string{"/v1/events?events=message%2Ccall.%2A", "/v1/events?after=1&events=message%2Ccall.%2A"}
	if err != done || !reflect.DeepEqual(ids, []int64{1, 2}) || !reflect.DeepEqual(asked, want) {
		t.Fatal(err, ids, asked)
	}
}

func TestAnEmptyListAndAClearedFieldAreSent(t *testing.T) {
	var body string
	server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		body = string(must(io.ReadAll(r.Body)))
		fmt.Fprint(w, "{}")
	}))
	defer server.Close()
	must(wigwag.New(server.URL, "key").Bots.Update(ctx, wigwag.BotsUpdate{ID: "1", PauseWords: []string{}}, wigwag.Clear("hours")))
	if body != `{"hours":null,"pause_words":[]}` {
		t.Fatal(body)
	}
}

func TestAWebhookIsBelievedOnlyWithTheRightSignature(t *testing.T) {
	type hook struct {
		body   []byte
		header http.Header
	}
	came := make(chan hook, 9)
	server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		came <- hook{must(io.ReadAll(r.Body)), r.Header}
	}))
	defer server.Close()
	must(client.Webhooks.Create(ctx, wigwag.WebhooksCreate{URL: wigwag.Ptr(server.URL), Device: wigwag.Ptr(device), Events: []string{"message"}, Secret: wigwag.Ptr("a long secret")}))
	must(client.Messages.SendText(ctx, send("Hook")))
	got := <-came
	event := must(wigwag.ReadWebhook(got.body, got.header, "a long secret"))
	if event.Payload.(*wigwag.MessagePayload).From == "" {
		t.Fatal(event)
	}
	old := got.header.Clone()
	old.Set("X-Webhook-Timestamp", "1700000000")
	for _, wrong := range []func() (*wigwag.WebhookEvent, error){
		func() (*wigwag.WebhookEvent, error) {
			return wigwag.ReadWebhook(got.body, got.header, "another secret")
		},
		func() (*wigwag.WebhookEvent, error) {
			return wigwag.ReadWebhook(append(got.body, ' '), got.header, "a long secret")
		},
		func() (*wigwag.WebhookEvent, error) { return wigwag.ReadWebhook(got.body, old, "a long secret") },
	} {
		if event, err := wrong(); err == nil {
			t.Fatal(event)
		}
	}
}
