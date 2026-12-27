// Package wavepost is the client for WavePost, the self-hosted WhatsApp gateway.
package wavepost

import (
	"bufio"
	"bytes"
	"context"
	"crypto/hmac"
	"crypto/sha256"
	"encoding/hex"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"math"
	"net/http"
	"net/url"
	"os"
	"path/filepath"
	"reflect"
	"strconv"
	"strings"
	"time"
)

// Client has every operation of the gateway, in groups: client.Messages.SendText(...). Goroutines may share one.
type Client struct {
	API

	// HTTP sends the requests. The one New makes gives the gateway 120 seconds for an answer.
	HTTP *http.Client

	url, key string
}

// New makes a client for the gateway at this address.
func New(url, key string) *Client {
	line := http.DefaultTransport.(*http.Transport).Clone()
	line.ResponseHeaderTimeout = 120 * time.Second
	line.MaxIdleConnsPerHost = line.MaxIdleConns // Two, the normal number, makes busy programs open a new one for most requests.
	c := &Client{HTTP: &http.Client{Transport: line}, url: strings.TrimRight(url, "/"), key: key}
	c.API = newAPI(c)
	return c
}

// Ptr makes a value for an optional field: Caption: wavepost.Ptr("For you").
func Ptr[T any](value T) *T { return &value }

// Error says that the gateway refused or failed. Code is a fixed word such as DEVICE_NOT_FOUND.
type Error struct {
	Status        int
	Code, Message string
}

func (e *Error) Error() string { return fmt.Sprintf("%s (%s)", e.Message, e.Code) }

// Option changes one request.
type Option func(*extra)

type extra struct {
	key   string
	clear []string
}

// IdempotencyKey makes a repeated request do its work once.
func IdempotencyKey(key string) Option { return func(e *extra) { e.key = key } }

// Clear empties settings by their names in the API. A field that is left out keeps its value.
func Clear(fields ...string) Option { return func(e *extra) { e.clear = fields } }

func call[T any](ctx context.Context, c *Client, verb, path string, in any, options []Option) (out T, err error) {
	var answer *http.Response
	if upload, ok := in.(Upload); ok && upload.File.here() {
		answer, err = c.upload(ctx, upload.File)
	} else {
		answer, err = open(ctx, c, verb, path, in, options)
	}
	if err != nil {
		return out, err
	}
	defer answer.Body.Close()
	content, err := io.ReadAll(answer.Body)
	if err == nil {
		err = json.Unmarshal(content, &out)
	}
	return out, err
}

func open(ctx context.Context, c *Client, verb, path string, in any, options []Option) (*http.Response, error) {
	var more extra
	for _, option := range options {
		option(&more)
	}
	fields := map[string]any{}
	if in != nil {
		given, err := c.plain(ctx, reflect.ValueOf(in))
		if err != nil {
			return nil, err
		}
		fields = given.(map[string]any)
	}
	for _, name := range more.clear {
		fields[name] = nil
	}
	parts := strings.Split(path, "/")
	for i, part := range parts {
		if strings.HasPrefix(part, "{") {
			name := strings.Trim(part, "{}")
			parts[i] = url.PathEscape(fmt.Sprint(fields[name]))
			delete(fields, name)
		}
	}
	path = strings.Join(parts, "/")
	header := http.Header{}
	if more.key != "" {
		header.Set("Idempotency-Key", more.key)
	}
	if verb == "GET" || verb == "DELETE" {
		asked := url.Values{}
		for name, value := range fields {
			if value != nil {
				asked.Set(name, query(value))
			}
		}
		if len(asked) > 0 {
			path += "?" + asked.Encode()
		}
		return c.send(ctx, verb, path, http.NoBody, 0, header)
	}
	body, err := json.Marshal(fields)
	if err != nil {
		return nil, err
	}
	header.Set("Content-Type", "application/json")
	return c.send(ctx, verb, path, bytes.NewReader(body), int64(len(body)), header)
}

// plain turns the input into maps and lists without the fields that were left out. It uploads every file on the way and
// puts its id in its place.
func (c *Client) plain(ctx context.Context, v reflect.Value) (any, error) {
	switch v.Kind() {
	case reflect.Pointer, reflect.Interface:
		if v.IsNil() {
			return nil, nil
		}
		return c.plain(ctx, v.Elem())
	case reflect.Struct:
		if v.Type().PkgPath() != reflect.TypeOf(Media{}).PkgPath() {
			return v.Interface(), nil
		}
		fields := map[string]any{}
		for i := 0; i < v.NumField(); i++ {
			name, rest, _ := strings.Cut(v.Type().Field(i).Tag.Get("json"), ",")
			if name == "-" || rest != "" && v.Field(i).IsNil() {
				continue
			}
			value, err := c.plain(ctx, v.Field(i))
			if err != nil {
				return nil, err
			}
			fields[name] = value
		}
		if media, ok := v.Interface().(Media); ok && media.here() {
			answer, err := call[Stored](ctx, c, "POST", "/v1/media", Upload{File: media}, nil)
			if err != nil {
				return nil, err
			}
			fields["id"] = answer.ID
			if media.Name == nil && media.Path != "" {
				fields["name"] = filepath.Base(media.Path)
			}
		}
		return fields, nil
	case reflect.Slice:
		if v.Type().Elem().Kind() == reflect.Uint8 {
			return v.Interface(), nil
		}
		list := make([]any, v.Len())
		for i := range list {
			value, err := c.plain(ctx, v.Index(i))
			if err != nil {
				return nil, err
			}
			list[i] = value
		}
		return list, nil
	case reflect.Map:
		fields := map[string]any{}
		for _, name := range v.MapKeys() {
			value, err := c.plain(ctx, v.MapIndex(name))
			if err != nil {
				return nil, err
			}
			fields[fmt.Sprint(name)] = value
		}
		return fields, nil
	}
	return v.Interface(), nil
}

func query(value any) string {
	list, ok := value.([]any)
	if !ok {
		return fmt.Sprint(value)
	}
	words := make([]string, len(list))
	for i, one := range list {
		words[i] = fmt.Sprint(one)
	}
	return strings.Join(words, ",")
}

func (m Media) here() bool { return m.Path != "" || m.Bytes != nil }

func (c *Client) upload(ctx context.Context, media Media) (*http.Response, error) {
	var source io.Reader = bytes.NewReader(media.Bytes)
	size := int64(len(media.Bytes))
	if media.Path != "" {
		file, err := os.Open(media.Path)
		if err != nil {
			return nil, err
		}
		defer file.Close()
		about, err := file.Stat()
		if err != nil {
			return nil, err
		}
		source, size = file, about.Size()
	}
	edge := strconv.FormatInt(time.Now().UnixNano(), 36) + "-wavepost-file"
	head := "--" + edge + "\r\nContent-Disposition: form-data; name=\"file\"; filename=\"file\"\r\n\r\n"
	tail := "\r\n--" + edge + "--\r\n"
	body := io.MultiReader(strings.NewReader(head), source, strings.NewReader(tail))
	header := http.Header{"Content-Type": {"multipart/form-data; boundary=" + edge}}
	return c.send(ctx, "POST", "/v1/media", body, int64(len(head)+len(tail))+size, header)
}

func (c *Client) send(ctx context.Context, verb, path string, body io.Reader, size int64, header http.Header) (*http.Response, error) {
	request, err := http.NewRequestWithContext(ctx, verb, c.url+path, body)
	if err != nil {
		return nil, err
	}
	request.Header, request.ContentLength = header, size
	header.Set("Authorization", "Bearer "+c.key)
	answer, err := c.HTTP.Do(request)
	if err != nil || answer.StatusCode < 300 {
		return answer, err
	}
	defer answer.Body.Close()
	content, err := io.ReadAll(answer.Body)
	if err != nil {
		return nil, err
	}
	var told struct{ Error Error }
	if json.Unmarshal(content, &told) != nil || told.Error.Code == "" { // A proxy in front of the gateway answers with a page of its own.
		if len(content) > 200 {
			content = content[:200]
		}
		told.Error = Error{Code: fmt.Sprintf("HTTP_%d", answer.StatusCode), Message: strings.ToValidUTF8(string(content), "")}
		if len(content) == 0 {
			told.Error.Message = http.StatusText(answer.StatusCode)
		}
	}
	told.Error.Status = answer.StatusCode
	return nil, &told.Error
}

// Event is an event of the live stream or of the list.
type Event struct {
	// Nil when the event is not stored.
	ID *int64 `json:"id"`

	Event string `json:"event"`

	Device string `json:"device"`

	At int64 `json:"at"`

	// A pointer to the type of this event: *MessagePayload for message. An event this client does not know is a map.
	Data any `json:"data"`

	IDs []string `json:"ids"`
}

// WebhookEvent is what a webhook receives.
type WebhookEvent struct {
	Event string `json:"event"`

	DeviceID string `json:"device_id"`

	DeviceJID string `json:"device_jid"`

	Timestamp string `json:"timestamp"`

	// A pointer to the type of this event: *MessagePayload for message. An event this client does not know is a map.
	Payload any `json:"payload"`
}

// UnmarshalJSON gives Data the type of the event.
func (e *Event) UnmarshalJSON(text []byte) error {
	type fields Event
	var raw json.RawMessage
	e.Data = &raw
	if err := json.Unmarshal(text, (*fields)(e)); err != nil {
		return err
	}
	return payload(e.Event, raw, &e.Data)
}

// UnmarshalJSON gives Payload the type of the event.
func (e *WebhookEvent) UnmarshalJSON(text []byte) error {
	type fields WebhookEvent
	var raw json.RawMessage
	e.Payload = &raw
	if err := json.Unmarshal(text, (*fields)(e)); err != nil {
		return err
	}
	return payload(e.Event, raw, &e.Payload)
}

func payload(event string, text []byte, out *any) error {
	*out = nil
	if text == nil {
		return nil
	}
	if make, known := payloads[event]; known {
		*out = make()
		return json.Unmarshal(text, *out)
	}
	return json.Unmarshal(text, out)
}

// FollowOptions says which events to follow. Everything when left empty.
type FollowOptions struct {
	// Names such as message, or message.* for all that begin with it.
	Events []string

	// One device. All that the key may use when left out.
	Device string

	// The ID of the last event you have. What came after it is sent first.
	After *int64
}

// Follow gives every event to handle as it happens. After a lost connection it goes on where it stopped. It ends with the
// error of handle, or with that of ctx once it is cancelled.
func (c *Client) Follow(ctx context.Context, options FollowOptions, handle func(Event) error) error {
	asked := url.Values{}
	if len(options.Events) > 0 {
		asked.Set("events", strings.Join(options.Events, ","))
	}
	if options.Device != "" {
		asked.Set("device", options.Device)
	}
	if options.After != nil {
		asked.Set("after", fmt.Sprint(*options.After))
	}
	opened, wait := false, time.Second
	for {
		stop, err := c.listen(ctx, asked, handle, func() { opened, wait = true, time.Second })
		var refused *Error
		if stop || !opened || errors.As(err, &refused) && refused.Status < 500 {
			return err
		}
		select {
		case <-ctx.Done():
			return ctx.Err()
		case <-time.After(wait):
		}
		if wait *= 2; wait > 30*time.Second {
			wait = 30 * time.Second
		}
	}
}

// listen reads one connection to its end. It stops for good when an event cannot be read or handled.
func (c *Client) listen(ctx context.Context, asked url.Values, handle func(Event) error, opened func()) (stop bool, err error) {
	ctx, cancel := context.WithCancel(ctx)
	defer cancel()
	// The gateway says something every 15 seconds. A minute of silence is a dead connection.
	silence := time.AfterFunc(time.Minute, cancel)
	defer silence.Stop()
	path := "/v1/events"
	if len(asked) > 0 {
		path += "?" + asked.Encode()
	}
	answer, err := c.send(ctx, "GET", path, http.NoBody, 0, http.Header{})
	if err != nil {
		return false, err
	}
	defer answer.Body.Close()
	opened()
	lines := bufio.NewReader(answer.Body)
	for {
		line, err := lines.ReadBytes('\n')
		if err != nil {
			return false, err
		}
		silence.Reset(time.Minute)
		if !bytes.HasPrefix(line, []byte("data:")) {
			continue
		}
		var event Event
		if err := json.Unmarshal(line[5:], &event); err != nil {
			return true, err
		}
		if event.ID != nil {
			asked.Set("after", fmt.Sprint(*event.ID))
		}
		silence.Stop() // Handling it may take longer than a minute.
		if err := handle(event); err != nil {
			return true, err
		}
		silence.Reset(time.Minute)
	}
}

// ReadWebhook gives the event in a request to your webhook, or an error when the signature is wrong or older than five
// minutes. The body has to be the body as it arrived, before anything parsed it.
func ReadWebhook(body []byte, header http.Header, secret string) (*WebhookEvent, error) {
	at := header.Get("X-Webhook-Timestamp")
	code := hmac.New(sha256.New, []byte(secret))
	code.Write([]byte(at + "."))
	code.Write(body)
	right := "sha256=" + hex.EncodeToString(code.Sum(nil))
	if !hmac.Equal([]byte(right), []byte(header.Get("X-Webhook-Signature-256"))) {
		return nil, errors.New("the signature of the webhook is wrong")
	}
	seconds, err := strconv.ParseInt(at, 10, 64)
	if err != nil || math.Abs(time.Since(time.Unix(seconds, 0)).Seconds()) > 300 {
		return nil, errors.New("the webhook is older than five minutes")
	}
	event := new(WebhookEvent)
	return event, json.Unmarshal(body, event)
}
