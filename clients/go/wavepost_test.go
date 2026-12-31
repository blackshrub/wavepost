// Runs against a practice gateway: clients/try.sh starts one and sets WAVEPOST_URL and WAVEPOST_KEY.
package wavepost_test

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

	wavepost "github.com/blackshrub/wavepost/clients/go"
)

const device, to = "go", "447700900001"

var (
	ctx    = context.Background()
	client = wavepost.New(os.Getenv("WAVEPOST_URL"), os.Getenv("WAVEPOST_KEY"))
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

func send(text string) wavepost.MessagesSendText {
	return wavepost.MessagesSendText{Device: device, To: to, Text: text}
}

func TestMain(m *testing.M) {
	must(client.Devices.Create(ctx, wavepost.DevicesCreate{ID: wavepost.Ptr(device)}))
	must(client.Devices.QR(ctx, wavepost.DevicesQR{Device: device}))
	until(func() bool {
		return must(client.Devices.Get(ctx, wavepost.DevicesGet{Device: device})).State == "logged_in"
	})
	os.Exit(m.Run())
}

func TestATextIsSentOnceAndRead(t *testing.T) {
	first := must(client.Messages.SendText(ctx, send("Hello"), wavepost.IdempotencyKey("order-1")))
	again := must(client.Messages.SendText(ctx, send("Hello"), wavepost.IdempotencyKey("order-1")))
	if first.ID == "" || first.ID != again.ID {
		t.Fatal(first.ID, again.ID)
	}
	until(func() bool {
		state := must(client.Messages.Get(ctx, wavepost.MessagesGet{Device: device, ID: first.ID})).State
		return state == "delivered" || state == "read"
	})
	for _, chat := range must(client.Chats.List(ctx, wavepost.ChatsList{Device: device, Limit: wavepost.Ptr[int64](5)})).Chats {
		if chat.ID == to+"@s.whatsapp.net" {
			return
		}
	}
	t.Fatal("the chat is not in the list")
}

func TestAnyKindOfMessage(t *testing.T) {
	sent := must(client.Messages.Send(ctx, wavepost.MessagesSend{Device: device, Type: "text", To: to, Text: wavepost.Ptr("Any")}))
	if sent.Kind != "text" {
		t.Fatal(sent.Kind)
	}
}

func TestAFileArrivesAsItWasSent(t *testing.T) {
	offer := wavepost.Media{Path: filepath.Join(t.TempDir(), "offer.txt")}
	if err := os.WriteFile(offer.Path, []byte("The offer"), 0o600); err != nil {
		t.Fatal(err)
	}
	for _, file := range []wavepost.Media{offer, {Bytes: []byte("The offer")}} {
		sent := must(client.Messages.SendDocument(ctx, wavepost.MessagesSendDocument{Device: device, To: to, File: file, Caption: wavepost.Ptr("For you")}))
		answer := must(client.Messages.File(ctx, wavepost.MessagesFile{Device: device, ID: sent.ID}))
		came := string(must(io.ReadAll(answer.Body)))
		answer.Body.Close()
		if sent.Kind != "document" || came != "The offer" {
			t.Fatal(sent.Kind, came)
		}
		if size := must(client.Media.Upload(ctx, wavepost.Upload{File: file})).Size; size != 9 {
			t.Fatal(size)
		}
	}
}

func TestAnErrorHasItsStatusAndCode(t *testing.T) {
	var refused *wavepost.Error
	_, err := client.Chats.List(ctx, wavepost.ChatsList{Device: "none"})
	if !errors.As(err, &refused) || refused.Status != 404 || refused.Code != "DEVICE_NOT_FOUND" {
		t.Fatal(err)
	}
	err = wavepost.New(os.Getenv("WAVEPOST_URL"), "wrong").Follow(ctx, wavepost.FollowOptions{}, func(wavepost.Event) error { return done })
	if !errors.As(err, &refused) || refused.Status != 401 || refused.Code != "UNKNOWN_KEY" {
		t.Fatal(err)
	}
}

func TestLiveEventsArrive(t *testing.T) {
	time.AfterFunc(300*time.Millisecond, func() { must(client.Messages.SendText(ctx, send("Live"))) })
	err := client.Follow(ctx, wavepost.FollowOptions{Device: device, Events: []string{"message"}}, func(event wavepost.Event) error {
		message := event.Data.(*wavepost.MessagePayload)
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
		fmt.Fprint(w, "data: {\"id\": ")
	}))
	defer server.Close()
	var ids []int64
	err := wavepost.New(server.URL, "key").Follow(ctx, wavepost.FollowOptions{Events: []string{"message", "call.*"}}, func(event wavepost.Event) error {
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
	must(wavepost.New(server.URL, "key").Bots.Update(ctx, wavepost.BotsUpdate{ID: "1", PauseWords: []string{}}, wavepost.Clear("hours")))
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
	must(client.Webhooks.Create(ctx, wavepost.WebhooksCreate{URL: wavepost.Ptr(server.URL), Device: wavepost.Ptr(device), Events: []string{"message"}, Secret: wavepost.Ptr("a long secret")}))
	must(client.Messages.SendText(ctx, send("Hook")))
	got := <-came
	event := must(wavepost.ReadWebhook(got.body, got.header, "a long secret"))
	if event.Payload.(*wavepost.MessagePayload).From == "" {
		t.Fatal(event)
	}
	old := got.header.Clone()
	old.Set("X-Webhook-Timestamp", "1700000000")
	for _, wrong := range []func() (*wavepost.WebhookEvent, error){
		func() (*wavepost.WebhookEvent, error) {
			return wavepost.ReadWebhook(got.body, got.header, "another secret")
		},
		func() (*wavepost.WebhookEvent, error) {
			return wavepost.ReadWebhook(append(got.body, ' '), got.header, "a long secret")
		},
		func() (*wavepost.WebhookEvent, error) { return wavepost.ReadWebhook(got.body, old, "a long secret") },
	} {
		if event, err := wrong(); err == nil {
			t.Fatal(event)
		}
	}
}
