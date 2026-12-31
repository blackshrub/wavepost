// Made by clients/make.mjs from /v1/openapi.json. Do not change it by hand.

package wavepost

// A setting that has a value, and where it comes from.
type Active struct {
	// `environment`, or `file` for the settings file in the data folder and for a secret in a file of its own.
	From string `json:"from"`

	Name string `json:"name"`

	// Nothing for a secret.
	Value *string `json:"value"`
}

type AddProxy struct {
	// Such as `socks5://user:password@host:1080`.
	Address string `json:"address"`

	// So many numbers go through it at most, for a provider that allows only some.
	Most *int64 `json:"most,omitempty"`
}

// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
type Address = string

// An invitation to run a channel. Send it with `messages.send_channel_admin_invite`.
type AdminInvite struct {
	Channel Address `json:"channel"`

	ExpiresAt *int64 `json:"expires_at"`

	Name string `json:"name"`
}

type AlbumItem struct {
	Caption *string `json:"caption,omitempty"`

	// An image or a video.
	File Media `json:"file"`
}

type AlbumItemAnswer struct {
	Caption *string `json:"caption,omitempty"`

	// An image or a video.
	File MediaAnswer `json:"file"`
}

type AlbumSize struct {
	ExpectedImageCount int64 `json:"expected_image_count"`

	ExpectedVideoCount int64 `json:"expected_video_count"`
}

type AllChanged struct {
	// Chats that were changed in this call.
	Changed int64 `json:"changed"`

	Failed []ChatFault `json:"failed"`

	// Send this as `after` to go on. Empty when no chat is left.
	Next *string `json:"next"`
}

type AllChats struct {
	// The `next` of the answer before.
	After *string `json:"after,omitempty"`

	// Only chats whose newest message is older than this, in unix seconds.
	Before *int64 `json:"before,omitempty"`

	// What happens to each chat. `clear` and `delete` count on all devices of this number and cannot be undone.
	Change ToAll `json:"change"`

	// Keep the messages with a star. Only for `clear`.
	KeepStarred *bool `json:"keep_starred,omitempty"`

	// Only `person` or `group` chats. All when left out.
	Kind *string `json:"kind,omitempty"`
}

type AllFields struct {
	Fields map[string]any `json:"fields"`
}

type AnyGraph struct {
	// The JSON to send.
	Body any `json:"body,omitempty"`

	// The verb of the request.
	Method GraphVerb `json:"method"`

	// The path below the version. `{number}`, `{account}` and `{catalog}` stand for the ids of this device, as in `{account}/assigned_users`.
	Path string `json:"path"`

	// What stands behind the question mark.
	Query map[string]string `json:"query,omitempty"`
}

// Which bot begins, and with what.
type Begin struct {
	ID string `json:"id"`

	// What the bot answers, as if the person had written it. A bot that speaks first needs none.
	Text *string `json:"text,omitempty"`

	// Your own values for this conversation.
	Variables map[string]any `json:"variables,omitempty"`
}

type Bill struct {
	// Three letters, such as `BRL`.
	Currency string `json:"currency"`

	// Nothing has to be delivered.
	Digital *bool `json:"digital,omitempty"`

	Discount *float64 `json:"discount,omitempty"`

	Items []BillLine `json:"items"`

	// The ways to pay. Without one the bill only shows what was ordered.
	Pay []Pay `json:"pay,omitempty"`

	// Your own number of the order. `messages.send_order_status` names it again.
	Reference string `json:"reference"`

	Shipping *float64 `json:"shipping,omitempty"`

	Tax *float64 `json:"tax,omitempty"`
}

type BillAnswer struct {
	// Three letters, such as `BRL`.
	Currency string `json:"currency"`

	// Nothing has to be delivered.
	Digital bool `json:"digital"`

	Discount *float64 `json:"discount,omitempty"`

	Items []BillLineAnswer `json:"items"`

	// The ways to pay. Without one the bill only shows what was ordered.
	Pay []Pay `json:"pay"`

	// Your own number of the order. `messages.send_order_status` names it again.
	Reference string `json:"reference"`

	Shipping *float64 `json:"shipping,omitempty"`

	Tax *float64 `json:"tax,omitempty"`
}

type BillLine struct {
	// Your own code of the product.
	Code *string `json:"code,omitempty"`

	Name string `json:"name"`

	// For one piece.
	Price float64 `json:"price"`

	Quantity *int64 `json:"quantity,omitempty"`

	// Lower than the price, which is then shown crossed out.
	SalePrice *float64 `json:"sale_price,omitempty"`
}

type BillLineAnswer struct {
	// Your own code of the product.
	Code *string `json:"code,omitempty"`

	Name string `json:"name"`

	// For one piece.
	Price float64 `json:"price"`

	Quantity int64 `json:"quantity"`

	// Lower than the price, which is then shown crossed out.
	SalePrice *float64 `json:"sale_price,omitempty"`
}

type Blast struct {
	Content ContentAnswer `json:"content"`

	Counts Counts `json:"counts"`

	CreatedAt int64 `json:"created_at"`

	ID string `json:"id"`

	IntervalSeconds int64 `json:"interval_seconds"`

	// Why it stopped by itself, or the last problem.
	LastError *string `json:"last_error"`

	Name string `json:"name"`

	StartsAt int64 `json:"starts_at"`

	// `waiting`, `running`, `paused`, `completed` or `cancelled`.
	Status string `json:"status"`

	UpdatedAt int64 `json:"updated_at"`
}

type Blocked struct {
	BlockedAt *int64 `json:"blocked_at"`

	ID string `json:"id"`
}

// A bot of a device. Its keys are never shown.
type Bot struct {
	// How many times it answered.
	Answers int64 `json:"answers"`

	Chats Where `json:"chats"`

	Choices Choices `json:"choices"`

	// Wait until the person wrote nothing for so many seconds, and give the bot everything at once. At most 60.
	CollectSeconds int64 `json:"collect_seconds"`

	CreatedAt int64 `json:"created_at"`

	// Words in an answer of the bot that end the conversation, such as `#end`. The person does not see them.
	EndMark *string `json:"end_mark"`

	// A conversation ends when nobody wrote for so many minutes. 1440 when left out, 0 means never.
	EndsAfterMinutes int64 `json:"ends_after_minutes"`

	// Never these people and groups.
	Except []Address `json:"except"`

	// Where the bot's program reaches this gateway, such as `https://whatsapp.example.com`. With it the bot gets links to the files people send. They work for a day and need no key.
	GatewayURL *string `json:"gateway_url"`

	// Sent when a conversation ends by a word or by silence.
	Goodbye *string `json:"goodbye"`

	// Whether a key for the program is kept here.
	HasKey bool `json:"has_key"`

	Hours *HoursAnswer `json:"hours"`

	ID string `json:"id"`

	LastAt *int64 `json:"last_at"`

	// What went wrong the last time. Empty again after the next answer.
	LastError *string `json:"last_error"`

	LastErrorAt *int64 `json:"last_error_at"`

	Listen *ListenAnswer `json:"listen"`

	// Whether a key for `listen` is kept here.
	ListenHasKey bool `json:"listen_has_key"`

	Match Match `json:"match"`

	// More answers than this to one chat within an hour look like two robots that talk to each other, and the bot goes quiet there for an hour. 100 when left out, 0 means no limit.
	MostAnswersPerHour int64 `json:"most_answers_per_hour"`

	Name string `json:"name"`

	Nudge *NudgeAnswer `json:"nudge"`

	// Sent when the bot cannot answer.
	OnFailure *string `json:"on_failure"`

	// Only these people and groups.
	Only []Address `json:"only"`

	// In a group, answer only when somebody mentions this number or replies to it.
	OnlyWhenNamed bool `json:"only_when_named"`

	// Stay silent where your side wrote the first message of the last 24 hours.
	OnlyWhenTheyStart bool `json:"only_when_they_start"`

	// When your side writes exactly one of these in a chat, the bot is quiet there until it is resumed.
	PauseWords []string `json:"pause_words"`

	Paused bool `json:"paused"`

	// Words in an answer of the bot that call a person, such as `#person`. The person does not see them.
	PersonMark *string `json:"person_mark"`

	// Whoever writes exactly one of these gets a person. The bot is quiet from then on.
	PersonWords []string `json:"person_words"`

	// So long the bot is quiet in a chat after a person of your side wrote there or was called. 60 when left out, 0 means it goes on at once, -1 means until it is resumed.
	QuietMinutesAfterPerson int64 `json:"quiet_minutes_after_person"`

	// Give emoji reactions to the bot too.
	Reactions bool `json:"reactions"`

	// A new conversation starts no sooner than so many minutes after the last one ended.
	RestartAfterMinutes int64 `json:"restart_after_minutes"`

	// When your side writes exactly one of these in a chat, the bot answers there again.
	ResumeWords []string `json:"resume_words"`

	// The program that answers.
	Service ServiceAnswer `json:"service"`

	// Every paragraph becomes its own message.
	Split bool `json:"split"`

	// Whoever writes exactly one of these ends the conversation.
	StopWords []string `json:"stop_words"`

	// Show "typing" while the bot thinks.
	Typing bool `json:"typing"`

	// Show "typing" for so many seconds before each message of the answer. At most 30.
	TypingSeconds int64 `json:"typing_seconds"`

	// Your own values for the bot, next to what it knows about the person.
	Variables map[string]any `json:"variables"`

	// Words that start it. Empty means every message. Bots with words come before bots without.
	Words []string `json:"words"`
}

type BucketMetrics struct {
	// Why the last attempt failed. Missing while all is well.
	Error *string `json:"error,omitempty"`

	// Files that are only on the disk so far.
	Waiting int64 `json:"waiting"`
}

type BucketWish struct {
	// The name of the bucket.
	Bucket string `json:"bucket"`

	// The address of the server, such as `https://minio.example.com`. Amazon S3 when left out.
	Endpoint *string `json:"endpoint,omitempty"`

	// The name of the bucket always stands in the path of the address.
	InPath *bool `json:"in_path,omitempty"`

	// The id of the access key.
	KeyID string `json:"key_id"`

	// In front of the name of every file, such as `whatsapp/shop`.
	Prefix *string `json:"prefix,omitempty"`

	// Such as `ap-southeast-3`. Your own server rarely needs one.
	Region *string `json:"region,omitempty"`

	// The secret of the access key. Nothing shows it again.
	Secret string `json:"secret"`
}

type Business struct {
	Address *string `json:"address"`

	Categories []Category `json:"categories"`

	Description *string `json:"description"`

	Email *string `json:"email"`

	Hours []Opening `json:"hours"`

	ID string `json:"id"`

	Timezone *string `json:"timezone"`

	Websites []string `json:"websites"`
}

// Put products of this number together under one name.
type BusinessAddCollection struct {
	// At most 30 characters.
	Name string `json:"name"`

	// The ids of the products.
	Products []string `json:"products"`
}

// Add a product to the catalog of this number. The first one makes the catalog too.
type BusinessAddProduct struct {
	// The number your business uses for it. No two products share one.
	Code *string `json:"code,omitempty"`

	// Three letters, such as `USD`. Needed with a price.
	Currency *string `json:"currency,omitempty"`

	// The words under the product.
	Description *string `json:"description,omitempty"`

	// Keep it in the catalog without showing it to anybody.
	Hidden *bool `json:"hidden,omitempty"`

	// The name of the product, as customers see it.
	Name string `json:"name"`

	// 1 to 10 pictures, the first one is the cover. WhatsApp takes no product without a picture.
	Pictures []Media `json:"pictures"`

	// Such as `12.5`. A product may go without a price.
	Price *float64 `json:"price,omitempty"`

	// The lower price, in the same units as `price`.
	SalePrice *float64 `json:"sale_price,omitempty"`

	// Page of the product in your shop.
	URL *string `json:"url,omitempty"`
}

// Change the business profile of this number. Only the fields you send change.
type BusinessChange struct {
	// The street and town of the business.
	Address *string `json:"address,omitempty"`

	// Whether people can put products in a cart and order them.
	Cart *bool `json:"cart,omitempty"`

	// The ids of what kind of business this is, as in `business.get`.
	Categories []string `json:"categories,omitempty"`

	// What the business does, as its profile shows it.
	Description *string `json:"description,omitempty"`

	// The mail address customers see.
	Email *string `json:"email,omitempty"`

	// When the business is open. An empty list takes the hours away.
	Hours []NewOpening `json:"hours,omitempty"`

	// A line below the hours, such as "Closed on holidays".
	HoursNote *string `json:"hours_note,omitempty"`

	// Degrees north, below zero for south.
	Latitude *float64 `json:"latitude,omitempty"`

	// Degrees east, below zero for west.
	Longitude *float64 `json:"longitude,omitempty"`

	// The time zone of the hours, such as `Europe/London`.
	Timezone *string `json:"timezone,omitempty"`

	// The pages of the business.
	Websites []string `json:"websites,omitempty"`
}

type Busy struct {
	Device string `json:"device"`

	// A chat, or a person.
	ID string `json:"id"`

	Messages int64 `json:"messages"`

	Name *string `json:"name"`
}

type Button struct {
	ID *string `json:"id,omitempty"`

	Text *string `json:"text,omitempty"`

	// One of reply, url, call, copy, pix, other.
	Type string `json:"type"`

	URL *string `json:"url,omitempty"`

	Phone *string `json:"phone,omitempty"`

	Code *string `json:"code,omitempty"`

	Key *string `json:"key,omitempty"`

	KeyType *PixKind `json:"key_type,omitempty"`

	Name *string `json:"name,omitempty"`

	Params any `json:"params,omitempty"`
}

type Call struct {
	AnsweredAt *int64 `json:"answered_at"`

	// WavePost declined it, because the device is set to do that.
	AutoRejected bool `json:"auto_rejected"`

	// `incoming` or `outgoing`.
	Direction string `json:"direction"`

	EndedAt *int64 `json:"ended_at"`

	// The other side: who called, or who was called.
	From string `json:"from"`

	Group *string `json:"group"`

	ID string `json:"id"`

	Platform *string `json:"platform"`

	Reason *string `json:"reason"`

	// The recording, a stored file.
	RecordingID *string `json:"recording_id"`

	StartedAt int64 `json:"started_at"`

	// `ringing`, `answered`, `declined`, `missed` or `ended`, and `calling` or `unanswered` for an outgoing one.
	State string `json:"state"`

	Version *string `json:"version"`

	Video bool `json:"video"`
}

// Make a link that starts a call for whoever opens it.
type CallLink struct {
	// A link for calls with pictures.
	Video *bool `json:"video,omitempty"`
}

// What each side of a recorded call said.
type CallWords struct {
	// This number.
	Ours string `json:"ours"`

	// The other person.
	Theirs string `json:"theirs"`
}

type Calls struct {
	// Newest first.
	Calls []Call `json:"calls"`

	Total int64 `json:"total"`
}

type Card struct {
	Buttons []Button `json:"buttons"`

	// An image or a video.
	File Media `json:"file"`

	Footer *string `json:"footer,omitempty"`

	Text string `json:"text"`

	Title *string `json:"title,omitempty"`
}

type CardAnswer struct {
	Buttons []Button `json:"buttons"`

	// An image or a video.
	File MediaAnswer `json:"file"`

	Footer *string `json:"footer,omitempty"`

	Text string `json:"text"`

	Title string `json:"title"`
}

// What came in with one number.
type Carried struct {
	Files int64 `json:"files"`

	ID string `json:"id"`

	Messages int64 `json:"messages"`

	// Messages that waited when the file was made. They are marked as failed, because they may have gone out since.
	NotSent int64 `json:"not_sent"`

	// Blasts that ran when the file was made. They are paused.
	PausedBlasts int64 `json:"paused_blasts"`

	Phone *string `json:"phone"`
}

type Category struct {
	ID string `json:"id"`

	Name string `json:"name"`
}

// What happened to one person in a request about several.
type Change struct {
	// WhatsApp's code when it refused: 403 privacy, 408 left recently, 409 already there, 419 group full.
	Error *string `json:"error"`

	ID string `json:"id"`

	// Send this code in a private invitation when the person cannot be added directly.
	InviteCode *string `json:"invite_code"`

	InviteExpiresAt *int64 `json:"invite_expires_at"`

	Ok bool `json:"ok"`
}

type ChangeSettings struct {
	// Such as `{"WAVEPOST_KEEP_FILES_DAYS": "90"}`. `null` takes a setting away. docs/settings.md lists all of them.
	Settings map[string]*string `json:"settings"`
}

type ChangeShop struct {
	// People can put products into a cart.
	IsCartEnabled *bool `json:"is_cart_enabled,omitempty"`

	// People see the catalog on the profile.
	IsCatalogVisible *bool `json:"is_catalog_visible,omitempty"`
}

type Channel struct {
	CreatedAt *int64 `json:"created_at"`

	Description *string `json:"description"`

	// Empty when WhatsApp does not say.
	Followers *int64 `json:"followers"`

	ID string `json:"id"`

	Link *string `json:"link"`

	Muted *bool `json:"muted"`

	Name string `json:"name"`

	PictureURL *string `json:"picture_url"`

	// `owner`, `admin`, `subscriber` or `guest`.
	Role *string `json:"role"`

	// `active`, `suspended` or `geosuspended`.
	State string `json:"state"`

	Verified bool `json:"verified"`
}

// Create a channel.
type ChannelCreate struct {
	// What the channel is about.
	Description *string `json:"description,omitempty"`

	// The name of the channel.
	Name string `json:"name"`
}

type ChannelMessage struct {
	Forwards *int64 `json:"forwards"`

	ID *string `json:"id"`

	Kind string `json:"kind"`

	Reactions []Count `json:"reactions"`

	// The number other channel operations use to name this message.
	ServerID int64 `json:"server_id"`

	Text *string `json:"text"`

	Timestamp int64 `json:"timestamp"`

	Views *int64 `json:"views"`
}

type ChannelTeam struct {
	// Only admins are told.
	Admins *int64 `json:"admins"`

	// Whether posts can show which admin wrote them.
	NamesShown *bool `json:"names_shown"`

	// The name this number shows as an admin.
	OwnName *string `json:"own_name"`
}

type Chat struct {
	Archived bool `json:"archived"`

	DisappearingSeconds int64 `json:"disappearing_seconds"`

	ID string `json:"id"`

	// `person`, `group`, `channel` or `list`.
	Kind string `json:"kind"`

	// The labels of WhatsApp Business on this chat.
	Labels []OnChat `json:"labels,omitempty"`

	LastAt *int64 `json:"last_at"`

	// A bot wrote the newest message.
	LastByBot bool `json:"last_by_bot"`

	LastFromMe *bool `json:"last_from_me"`

	LastKind *string `json:"last_kind"`

	// How far your own newest message is, as in the `state` of a message.
	LastState *string `json:"last_state,omitempty"`

	// The start of the newest message. A blast does not take the place of what was said before it.
	LastText *string `json:"last_text"`

	// -1 for always.
	MutedUntil *int64 `json:"muted_until"`

	Name *string `json:"name"`

	// With `pictures`: the address of the picture. It works for some days.
	PictureURL *string `json:"picture_url,omitempty"`

	Pinned bool `json:"pinned"`

	Unread int64 `json:"unread"`

	// Somebody asked for a person, or the bot did, and nobody of your side has written since.
	WaitsForPerson bool `json:"waits_for_person"`
}

type ChatFault struct {
	Chat string `json:"chat"`

	Error string `json:"error"`
}

type Chats struct {
	// Pinned chats first, then by the time of the newest message. A blast does not move a chat.
	Chats []Chat `json:"chats"`

	Total int64 `json:"total"`
}

type CheckProxy struct {
	// Try this address instead of the one in use.
	Proxy *string `json:"proxy,omitempty"`
}

// What a trial of a proxy found.
type Checked struct {
	Error *string `json:"error"`

	// The address the proxy leaves from, and its country.
	Exit *Exit `json:"exit"`

	Reachable bool `json:"reachable"`

	// The HTTP status WhatsApp Web answered with.
	Status *int64 `json:"status"`

	// The proxy that was tried, without its name and password. Nothing for a direct connection.
	Through *string `json:"through"`

	TookMs int64 `json:"took_ms"`
}

type Checked2 struct {
	BusinessName *string `json:"business_name"`

	ID string `json:"id"`

	IsBusiness bool `json:"is_business"`

	Lid *string `json:"lid"`

	OnWhatsapp bool `json:"on_whatsapp"`

	Phone *string `json:"phone"`

	Username *string `json:"username"`

	// How far WhatsApp vouches for the name of a business: `high` or `low`. Nothing when it does not say.
	VerifiedLevel *string `json:"verified_level,omitempty"`
}

// How the answers to pick from look in the chat. One of list, poll, numbers, buttons.
type Choices = string

// The official account of a device, without its secrets.
type CloudAccount struct {
	AccountID string `json:"account_id"`

	CatalogID *string `json:"catalog_id"`

	// The number as Meta describes it now. Missing when Meta did not answer.
	Number *CloudNumber `json:"number,omitempty"`

	PhoneNumberID string `json:"phone_number_id"`

	// The address in place of Meta's own, when `cloud.connect` got one.
	Server *string `json:"server,omitempty"`

	Since int64 `json:"since"`

	// What still has to be done, in a sentence. Missing when all is well.
	Todo *string `json:"todo,omitempty"`

	// Meta asks for this word when you enter the address of the webhook in its dashboard.
	VerifyToken string `json:"verify_token"`

	Version string `json:"version"`

	// Where Meta has to send its webhooks. Without `gateway` it is only the path.
	Webhook string `json:"webhook"`
}

// A form of several screens (a WhatsApp Flow) at Meta.
type CloudFlow struct {
	Categories []string `json:"categories"`

	// Where phones ask for the next screen.
	EndpointUri *string `json:"endpoint_uri,omitempty"`

	ID string `json:"id"`

	Name *string `json:"name"`

	// Shows the flow in a browser, for 30 days.
	Preview any `json:"preview,omitempty"`

	// `DRAFT`, `PUBLISHED`, `DEPRECATED`, `BLOCKED` or `THROTTLED`.
	Status *string `json:"status"`

	// What is wrong with its screens, as Meta says it.
	ValidationErrors []any `json:"validation_errors"`
}

// One page of what Meta has. `after` opens the next one.
type CloudFlowPage struct {
	// Send this as `after` to get the next page. Missing on the last one.
	After *string `json:"after,omitempty"`

	Items []CloudFlow `json:"items"`
}

// What Meta gives back after something was made there.
type CloudMade struct {
	Category *string `json:"category,omitempty"`

	ID string `json:"id"`

	Status *string `json:"status,omitempty"`

	ValidationErrors []any `json:"validation_errors,omitempty"`
}

// A file that Meta keeps for 30 days.
type CloudMedia struct {
	FileSize any `json:"file_size,omitempty"`

	ID string `json:"id"`

	MimeType *string `json:"mime_type,omitempty"`

	Sha256 *string `json:"sha256,omitempty"`
}

// A phone number at Meta.
type CloudNumber struct {
	CodeVerificationStatus *string `json:"code_verification_status"`

	DisplayPhoneNumber *string `json:"display_phone_number"`

	ID string `json:"id"`

	// How many people a day this number may write to first, such as `TIER_1K`.
	MessagingLimitTier *string `json:"messaging_limit_tier"`

	NameStatus *string `json:"name_status"`

	// `CLOUD_API` once the number is registered.
	PlatformType *string `json:"platform_type"`

	// `GREEN`, `YELLOW`, `RED` or `UNKNOWN`: what people think of the messages.
	QualityRating *string `json:"quality_rating"`

	// Such as `CONNECTED`, `PENDING` or `BANNED`.
	Status *string `json:"status"`

	Throughput any `json:"throughput"`

	// The name that people see.
	VerifiedName *string `json:"verified_name"`
}

// One page of what Meta has. `after` opens the next one.
type CloudNumberPage struct {
	// Send this as `after` to get the next page. Missing on the last one.
	After *string `json:"after,omitempty"`

	Items []CloudNumber `json:"items"`
}

// A QR code and a link that open a chat with a text already written.
type CloudQrCode struct {
	Code string `json:"code"`

	DeepLinkURL *string `json:"deep_link_url"`

	PrefilledMessage *string `json:"prefilled_message"`

	// The picture of the QR code.
	QRImageURL *string `json:"qr_image_url,omitempty"`
}

// One page of what Meta has. `after` opens the next one.
type CloudQrCodePage struct {
	// Send this as `after` to get the next page. Missing on the last one.
	After *string `json:"after,omitempty"`

	Items []CloudQrCode `json:"items"`
}

// The shop of the number.
type CloudShop struct {
	ID *string `json:"id"`

	// People can put products into a cart.
	IsCartEnabled *bool `json:"is_cart_enabled"`

	// People see the catalog on the profile.
	IsCatalogVisible *bool `json:"is_catalog_visible"`
}

// A template at Meta.
type CloudTemplate struct {
	// `MARKETING`, `UTILITY` or `AUTHENTICATION`.
	Category *string `json:"category"`

	// Its parts, in Meta's own form.
	Components []any `json:"components"`

	ID string `json:"id"`

	Language *string `json:"language"`

	Name string `json:"name"`

	QualityScore any `json:"quality_score,omitempty"`

	// Why Meta did not approve it.
	RejectedReason *string `json:"rejected_reason,omitempty"`

	// `APPROVED`, `PENDING`, `REJECTED`, `PAUSED` or `DISABLED`.
	Status *string `json:"status"`
}

// One page of what Meta has. `after` opens the next one.
type CloudTemplatePage struct {
	// Send this as `after` to get the next page. Missing on the last one.
	After *string `json:"after,omitempty"`

	Items []CloudTemplate `json:"items"`
}

// The token that a customer's sign-up gives you.
type CloudToken struct {
	// Send it with `cloud.connect`. Nothing shows it again.
	Token string `json:"token"`
}

// It has no `Debug`, so the token and the secret cannot end up in a log.
type CloudWish struct {
	// The id of the WhatsApp Business account that the number belongs to.
	AccountID string `json:"account_id"`

	// The secret of your app at Meta. It proves that a webhook really comes from Meta.
	AppSecret string `json:"app_secret"`

	// The id of the catalog whose products this number shows.
	CatalogID *string `json:"catalog_id,omitempty"`

	// Where Meta reaches this gateway, such as `https://whatsapp.example.com`. With it, WavePost points the webhook of the number here by itself, and you change nothing in Meta's dashboard.
	Gateway *string `json:"gateway,omitempty"`

	// Meta's id of the phone number, a long number that is not the phone number itself.
	PhoneNumberID string `json:"phone_number_id"`

	// Another address for Meta's API, for a proxy of your own or for tests.
	Server *string `json:"server,omitempty"`

	// The access token of a system user, with the rights `whatsapp_business_messaging` and `whatsapp_business_management`. Nothing shows it again.
	Token string `json:"token"`

	// The version of Meta's API, such as `v27.0`. The newest one that this WavePost knows when left out.
	Version *string `json:"version,omitempty"`
}

// One of sms, voice.
type CodeBy = string

type CodeChecked struct {
	// True once. The same code never works a second time.
	Ok bool `json:"ok"`

	// `wrong`, `expired`, `too_many_tries` or `no_code`, when it is not right.
	Reason *string `json:"reason,omitempty"`

	// How often the person can still try this code.
	TriesLeft int64 `json:"tries_left"`
}

type CodeSent struct {
	// When this person can get another code.
	AgainAt int64 `json:"again_at"`

	ExpiresAt int64 `json:"expires_at"`

	MessageID string `json:"message_id"`

	To string `json:"to"`
}

// A template at Meta for login codes.
type CodeTemplate struct {
	// The language of the template as Meta writes it, such as `en` or `pt_BR`.
	Language string `json:"language"`

	Name string `json:"name"`
}

type Collection struct {
	ID *string `json:"id"`

	// There may be more products than `products_limit` let through.
	More bool `json:"more"`

	Name *string `json:"name"`

	Products []Product `json:"products"`
}

type CollectionState struct {
	ID string `json:"id"`

	// What WhatsApp decided about it: `approved`, `pending` or `rejected`.
	Review *string `json:"review"`
}

type Collections struct {
	Collections []Collection `json:"collections"`

	Next *string `json:"next"`
}

// Create a community.
type CommunityCreate struct {
	// People need approval before they join.
	ApproveMembers *bool `json:"approve_members,omitempty"`

	// What the community is about.
	Description *string `json:"description,omitempty"`

	// Members may add groups without being admin.
	MembersCanAddGroups *bool `json:"members_can_add_groups,omitempty"`

	// The name of the community.
	Name string `json:"name"`
}

type Condition struct {
	Facts []Fact `json:"facts"`

	Next *string `json:"next"`

	// The worst of the facts.
	State Mood `json:"state"`

	Summary string `json:"summary"`
}

// How a number is connected to an inbox of Chatwoot.
type Connection struct {
	// The number in the address of Chatwoot, after `/accounts/`.
	AccountID int64 `json:"account_id"`

	// Also show what your programs send over the API. Each person they write to gets a conversation.
	APIMessages bool `json:"api_messages"`

	CreatedAt *int64 `json:"created_at"`

	Device string `json:"device"`

	// It comes from the environment of the gateway, and is changed there.
	FromEnvironment bool `json:"from_environment"`

	// Where Chatwoot reaches this gateway, such as `https://whatsapp.example.com`.
	Gateway *string `json:"gateway"`

	HasSecret bool `json:"has_secret"`

	HasToken bool `json:"has_token"`

	// The inbox to use. Left out, one is made.
	InboxID *int64 `json:"inbox_id"`

	// The name of an inbox that is made.
	InboxName *string `json:"inbox_name"`

	// Leave a message on WhatsApp when an agent deletes it in Chatwoot.
	KeepDeleted bool `json:"keep_deleted"`

	// Leave a chat unread on WhatsApp when an agent answers it.
	KeepUnread bool `json:"keep_unread"`

	// The language of what the gateway itself writes to the agents: `en`, `id`, `pt` or `es`.
	Language Language `json:"language"`

	// How the newest message to Chatwoot went.
	Last *Last `json:"last,omitempty"`

	// When the number is no longer linked, tell the agent who answers a link that links it again. Whoever reads that conversation in Chatwoot can use it, once. The browser of an agent has to reach `gateway` for it.
	LinkPage bool `json:"link_page"`

	// Start a new conversation when the last one is resolved. Otherwise that one opens again.
	NewConversation bool `json:"new_conversation"`

	// Send links without a preview.
	NoPreviews bool `json:"no_previews"`

	Paused bool `json:"paused"`

	// New conversations wait as pending, for a bot to look at them first.
	Pending bool `json:"pending"`

	// Show what is written on the phone as a private note, and not as an answer.
	PhoneAsNote bool `json:"phone_as_note"`

	// Proves that a request comes from Chatwoot. Taken from the inbox when you leave it out. Never shown again.
	Secret *string `json:"secret"`

	// Write the name of the agent above each answer.
	Sign bool `json:"sign"`

	// Chats that stay out of Chatwoot.
	SkipChats []Address `json:"skip_chats"`

	SkipGroups bool `json:"skip_groups"`

	// Point the inbox here, also when it sends its messages to another address now.
	TakeOver bool `json:"take_over"`

	// The access token of an administrator, from the profile settings of Chatwoot. Never shown again.
	Token *string `json:"token"`

	UpdatedAt *int64 `json:"updated_at"`

	// Where Chatwoot is, such as `https://chat.example.com`.
	URL string `json:"url"`

	// Where the inbox sends the answers of the agents.
	WebhookURL *string `json:"webhook_url"`
}

type Contact struct {
	// This number blocked the person.
	Blocked bool `json:"blocked"`

	// A favourite in the app on the phone.
	Favorite bool `json:"favorite"`

	// Your own fields, such as a customer number. WhatsApp never sees them.
	Fields map[string]any `json:"fields,omitempty"`

	ID string `json:"id"`

	// The labels of WhatsApp Business on the chat with this person.
	Labels []OnChat `json:"labels,omitempty"`

	// WhatsApp's hidden id of this person.
	Lid *string `json:"lid"`

	// The best name known: from the address book, or else the one the person chose.
	Name *string `json:"name"`

	// Your own note. WhatsApp never sees it.
	Note *string `json:"note"`

	// The name the person chose.
	OwnName *string `json:"own_name"`

	// The note somebody wrote in the WhatsApp Business app.
	PhoneNote *string `json:"phone_note,omitempty"`

	// In the address book of the phone.
	Saved bool `json:"saved"`

	// From the address book of the phone.
	SavedName *string `json:"saved_name"`

	Username *string `json:"username"`
}

type ContactCard struct {
	Email *string `json:"email,omitempty"`

	Name string `json:"name"`

	Organization *string `json:"organization,omitempty"`

	// Phone number with country code. The person can then be opened in WhatsApp with one tap.
	Phone *string `json:"phone,omitempty"`

	URL *string `json:"url,omitempty"`

	// A complete vCard. It replaces the other fields.
	Vcard *string `json:"vcard,omitempty"`
}

// Check which numbers are on WhatsApp.
type ContactCheck struct {
	// At most 500 at a time.
	Phones []Address `json:"phones"`
}

type Contacts struct {
	Contacts []Contact `json:"contacts"`

	Total int64 `json:"total"`
}

type Content struct {
	// Show a preview of the first link in the text.
	LinkPreview *bool `json:"link_preview,omitempty"`

	Text *string `json:"text,omitempty"`

	// One of text, link, image, video, gif, video_note, voice, audio, document, sticker, location, live_location, contacts, poll, quiz, event, list, buttons, carousel, product, products, catalog, order, bill, order_status, invoice, payment_request, scheduled_call, channel_invite, raw, group_invite, channel_admin_invite, album, phone_request, location_request, template, flow, other, unreadable, choice.
	Type string `json:"type"`

	Description *string `json:"description,omitempty"`

	Picture *Media `json:"picture,omitempty"`

	Title *string `json:"title,omitempty"`

	URL *string `json:"url,omitempty"`

	Caption *string `json:"caption,omitempty"`

	// Shrink it to 1280 pixels first, like the phone app does.
	Compress *bool `json:"compress,omitempty"`

	File *Media `json:"file,omitempty"`

	ViewOnce *bool `json:"view_once,omitempty"`

	Address *string `json:"address,omitempty"`

	Latitude *float64 `json:"latitude,omitempty"`

	Longitude *float64 `json:"longitude,omitempty"`

	Name *string `json:"name,omitempty"`

	AccuracyMeters *int64 `json:"accuracy_meters,omitempty"`

	// Direction in degrees from north.
	Heading *int64 `json:"heading,omitempty"`

	// Counts up with every update of the same live location.
	Sequence *int64 `json:"sequence,omitempty"`

	// Meters per second.
	Speed *float64 `json:"speed,omitempty"`

	Contacts []ContactCard `json:"contacts,omitempty"`

	// How many answers one person may pick. One when left out.
	Choices *int64 `json:"choices,omitempty"`

	EndsAt *int64 `json:"ends_at,omitempty"`

	// The people in the chat do not see who voted for what. You still do.
	HiddenVoters *bool `json:"hidden_voters,omitempty"`

	Options []string `json:"options,omitempty"`

	Question *string `json:"question,omitempty"`

	// The right answer, written exactly like in `options`.
	Correct *string `json:"correct,omitempty"`

	// Set when it was called off, which `messages.call_off` does.
	Canceled *bool `json:"canceled,omitempty"`

	// Let people bring guests.
	ExtraGuests *bool `json:"extra_guests,omitempty"`

	JoinLink *string `json:"join_link,omitempty"`

	Place *Place `json:"place,omitempty"`

	// Unix time in seconds.
	StartsAt *int64 `json:"starts_at,omitempty"`

	// The text on the button that opens the form.
	Button *string `json:"button,omitempty"`

	Footer *string `json:"footer,omitempty"`

	Sections any `json:"sections,omitempty"`

	Buttons []Button `json:"buttons,omitempty"`

	// 2 to 10 cards.
	Cards []Card `json:"cards,omitempty"`

	Currency *string `json:"currency,omitempty"`

	// The business that owns the catalog.
	Owner *Address `json:"owner,omitempty"`

	Price *float64 `json:"price,omitempty"`

	ProductID *string `json:"product_id,omitempty"`

	// Lower than the price, which is then shown crossed out.
	SalePrice *float64 `json:"sale_price,omitempty"`

	Items any `json:"items,omitempty"`

	// The id of the order.
	Order *string `json:"order,omitempty"`

	// The business that sells them.
	Seller *string `json:"seller,omitempty"`

	Token *string `json:"token,omitempty"`

	// The total times 1000.
	Total1000 *int64 `json:"total_1000,omitempty"`

	Bill *Bill `json:"bill,omitempty"`

	Note *string `json:"note,omitempty"`

	// The `reference` of the bill.
	Reference *string `json:"reference,omitempty"`

	Status *OrderStep `json:"status,omitempty"`

	Amount *float64 `json:"amount,omitempty"`

	ExpiresAt *int64 `json:"expires_at,omitempty"`

	Video *bool `json:"video,omitempty"`

	Channel *Address `json:"channel,omitempty"`

	// Such as `{"extendedTextMessage": {"text": "Hello"}}`. Bytes are base64. It goes out as it is, without mentions or an answer added.
	Message any `json:"message,omitempty"`

	// The code at the end of the invite link, or the one a group operation returned for this person.
	Code *string `json:"code,omitempty"`

	Group *Address `json:"group,omitempty"`

	// What fills the blanks, in Meta's own form: `[{"type": "body", "parameters": [{"type": "text", "text": "Ben"}]}]`.
	Components []any `json:"components,omitempty"`

	// The language of the template as Meta writes it, such as `id` or `en_US`.
	Language *string `json:"language,omitempty"`

	// What the first screen gets to show.
	Data any `json:"data,omitempty"`

	// Send a flow that is not published yet, to try it.
	Draft *bool `json:"draft,omitempty"`

	// The id of the flow, or its name.
	Flow *string `json:"flow,omitempty"`

	// The first screen. Without it, the endpoint of the flow is asked.
	Screen *string `json:"screen,omitempty"`

	Kind *string `json:"kind,omitempty"`

	Reason *string `json:"reason,omitempty"`

	// Where it was picked: `list`, `buttons`, `template` or `interactive`.
	From *string `json:"from,omitempty"`

	ID *string `json:"id,omitempty"`
}

type ContentAnswer struct {
	// Show a preview of the first link in the text.
	LinkPreview *bool `json:"link_preview,omitempty"`

	Text *string `json:"text,omitempty"`

	// One of text, link, image, video, gif, video_note, voice, audio, document, sticker, location, live_location, contacts, poll, quiz, event, list, buttons, carousel, product, products, catalog, order, bill, order_status, invoice, payment_request, scheduled_call, channel_invite, raw, group_invite, channel_admin_invite, album, phone_request, location_request, template, flow, other, unreadable, choice.
	Type string `json:"type"`

	Description *string `json:"description,omitempty"`

	Picture *MediaAnswer `json:"picture,omitempty"`

	Title *string `json:"title,omitempty"`

	URL *string `json:"url,omitempty"`

	Caption *string `json:"caption,omitempty"`

	// Shrink it to 1280 pixels first, like the phone app does.
	Compress *bool `json:"compress,omitempty"`

	File *MediaAnswer `json:"file,omitempty"`

	ViewOnce *bool `json:"view_once,omitempty"`

	Address *string `json:"address,omitempty"`

	Latitude *float64 `json:"latitude,omitempty"`

	Longitude *float64 `json:"longitude,omitempty"`

	Name *string `json:"name,omitempty"`

	AccuracyMeters *int64 `json:"accuracy_meters,omitempty"`

	// Direction in degrees from north.
	Heading *int64 `json:"heading,omitempty"`

	// Counts up with every update of the same live location.
	Sequence *int64 `json:"sequence,omitempty"`

	// Meters per second.
	Speed *float64 `json:"speed,omitempty"`

	Contacts []ContactCard `json:"contacts,omitempty"`

	// How many answers one person may pick. One when left out.
	Choices *int64 `json:"choices,omitempty"`

	EndsAt *int64 `json:"ends_at,omitempty"`

	// The people in the chat do not see who voted for what. You still do.
	HiddenVoters *bool `json:"hidden_voters,omitempty"`

	Options []string `json:"options,omitempty"`

	Question *string `json:"question,omitempty"`

	// The right answer, written exactly like in `options`.
	Correct *string `json:"correct,omitempty"`

	// Set when it was called off, which `messages.call_off` does.
	Canceled *bool `json:"canceled,omitempty"`

	// Let people bring guests.
	ExtraGuests *bool `json:"extra_guests,omitempty"`

	JoinLink *string `json:"join_link,omitempty"`

	Place *Place `json:"place,omitempty"`

	// Unix time in seconds.
	StartsAt *int64 `json:"starts_at,omitempty"`

	// The text on the button that opens the form.
	Button *string `json:"button,omitempty"`

	Footer *string `json:"footer,omitempty"`

	Sections any `json:"sections,omitempty"`

	Buttons []Button `json:"buttons,omitempty"`

	// 2 to 10 cards.
	Cards []CardAnswer `json:"cards,omitempty"`

	Currency *string `json:"currency,omitempty"`

	// The business that owns the catalog.
	Owner *Address `json:"owner,omitempty"`

	Price *float64 `json:"price,omitempty"`

	ProductID *string `json:"product_id,omitempty"`

	// Lower than the price, which is then shown crossed out.
	SalePrice *float64 `json:"sale_price,omitempty"`

	Items any `json:"items,omitempty"`

	// The id of the order.
	Order *string `json:"order,omitempty"`

	// The business that sells them.
	Seller *string `json:"seller,omitempty"`

	Token *string `json:"token,omitempty"`

	// The total times 1000.
	Total1000 *int64 `json:"total_1000,omitempty"`

	Bill *BillAnswer `json:"bill,omitempty"`

	Note *string `json:"note,omitempty"`

	// The `reference` of the bill.
	Reference *string `json:"reference,omitempty"`

	Status *OrderStep `json:"status,omitempty"`

	Amount *float64 `json:"amount,omitempty"`

	ExpiresAt *int64 `json:"expires_at,omitempty"`

	Video *bool `json:"video,omitempty"`

	Channel *Address `json:"channel,omitempty"`

	// Such as `{"extendedTextMessage": {"text": "Hello"}}`. Bytes are base64. It goes out as it is, without mentions or an answer added.
	Message any `json:"message,omitempty"`

	// The code at the end of the invite link, or the one a group operation returned for this person.
	Code *string `json:"code,omitempty"`

	Group *Address `json:"group,omitempty"`

	// What fills the blanks, in Meta's own form: `[{"type": "body", "parameters": [{"type": "text", "text": "Ben"}]}]`.
	Components []any `json:"components,omitempty"`

	// The language of the template as Meta writes it, such as `id` or `en_US`.
	Language *string `json:"language,omitempty"`

	// What the first screen gets to show.
	Data any `json:"data,omitempty"`

	// Send a flow that is not published yet, to try it.
	Draft *bool `json:"draft,omitempty"`

	// The id of the flow, or its name.
	Flow *string `json:"flow,omitempty"`

	// The first screen. Without it, the endpoint of the flow is asked.
	Screen *string `json:"screen,omitempty"`

	Kind *string `json:"kind,omitempty"`

	Reason *string `json:"reason,omitempty"`

	// Where it was picked: `list`, `buttons`, `template` or `interactive`.
	From *string `json:"from,omitempty"`

	ID *string `json:"id,omitempty"`
}

type Convert struct {
	File Media `json:"file"`

	To Fit `json:"to"`
}

type CopyFlows struct {
	// The account that has them now.
	FromAccount string `json:"from_account"`

	// The names of the flows. All of them when left out.
	Names []string `json:"names,omitempty"`
}

type Count struct {
	Count int64 `json:"count"`

	Name string `json:"name"`
}

// A country, with the two letters that `channels.directory` takes.
type Country struct {
	Code string `json:"code"`

	Name string `json:"name"`
}

type Counts struct {
	Cancelled int64 `json:"cancelled"`

	Delivered int64 `json:"delivered"`

	Failed int64 `json:"failed"`

	Pending int64 `json:"pending"`

	Read int64 `json:"read"`

	// Given to WhatsApp, no answer yet.
	Sending int64 `json:"sending"`

	// Accepted by WhatsApp, also counting the delivered and read ones.
	Sent int64 `json:"sent"`

	// Left out: opted out, or not on WhatsApp.
	Skipped int64 `json:"skipped"`

	Total int64 `json:"total"`
}

type CreateDevice struct {
	// Your own name for it, such as `shop`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// Go to WhatsApp through this proxy, such as `socks5://user:password@host:1080`.
	Proxy *string `json:"proxy,omitempty"`

	// Where to send the events of this device. More webhooks can be added later.
	Webhook *Wish `json:"webhook,omitempty"`
}

type CreateKey struct {
	// The only addresses it works from, such as `203.0.113.7` or `10.0.0.0/8`. All when left out.
	Addresses []string `json:"addresses,omitempty"`

	// The only devices this key may use. All devices when left out.
	Devices []string `json:"devices,omitempty"`

	// Unix time in seconds. The key never expires when left out.
	ExpiresAt *int64 `json:"expires_at,omitempty"`

	// For a script or an AI agent: whom it may write to, how much, when, and whether a person approves each message.
	Limits *Limits `json:"limits,omitempty"`

	// What the key is for, so that you know it again.
	Name string `json:"name"`

	// What the key may do. Give each key only what it needs.
	Permissions []Scope `json:"permissions"`

	// So many requests a minute at most. The next one gets 429 and how long to wait. No limit when left out.
	RequestsPerMinute *int64 `json:"requests_per_minute,omitempty"`
}

type Current struct {
	// Nothing when this device was in no call since the gateway started.
	Call *LiveCall `json:"call"`
}

type Delivery struct {
	Attempts int64 `json:"attempts"`

	Body any `json:"body"`

	CreatedAt int64 `json:"created_at"`

	Device string `json:"device"`

	Error *string `json:"error"`

	Event string `json:"event"`

	ID int64 `json:"id"`

	// The person or group it is about, when their name is known.
	Name *string `json:"name,omitempty"`

	// Nothing also while it waits for a webhook that pauses by itself.
	NextAt *int64 `json:"next_at"`

	// Sent along as `X-Webhook-Request-Id`, the same for every attempt.
	RequestID string `json:"request_id"`

	// `delivered`, `waiting` or `failed`.
	State string `json:"state"`

	// The status code of the last answer.
	Status *int64 `json:"status"`

	TookMs *int64 `json:"took_ms"`

	// The newest 20 tries, newest first. Only there when you ask for this delivery alone.
	Tries []Try `json:"tries,omitempty"`

	// Where it was sent, without a password and without what follows a question mark.
	URL string `json:"url"`

	Webhook string `json:"webhook"`
}

// Who gets a message: a phone number with country code, a username such as `@demo`, or the address of a group or channel.
type Destination = string

type Device struct {
	// What people read below the name of this number.
	About *string `json:"about,omitempty"`

	// How its messages travel: `phone` for a linked phone, `cloud` for Meta's official API, `relay` for a program of yours.
	Connection string `json:"connection"`

	CreatedAt int64 `json:"created_at"`

	ID string `json:"id"`

	// The number uses WhatsApp Business.
	IsBusiness bool `json:"is_business"`

	JID *string `json:"jid"`

	// WhatsApp's hidden id of this number. Others may mention it by this one.
	Lid *string `json:"lid"`

	// When its link with the phone ended, for a number that had one.
	LoggedOutAt *int64 `json:"logged_out_at,omitempty"`

	Name *string `json:"name"`

	// The address of its picture. It works for some days.
	PictureURL *string `json:"picture_url,omitempty"`

	RestrictedReason *string `json:"restricted_reason"`

	RestrictedUntil *int64 `json:"restricted_until"`

	// `logged_in` when it works, `connecting` while a QR code waits, `stopped` when somebody stopped it, otherwise `disconnected`.
	State string `json:"state"`

	// Your own tags for it, from `devices.change_settings`.
	Tags []string `json:"tags,omitempty"`

	Waiting int64 `json:"waiting"`
}

// The counters start at zero with the server.
type DeviceMetrics struct {
	Failed int64 `json:"failed"`

	ID string `json:"id"`

	Linked bool `json:"linked"`

	Online bool `json:"online"`

	Received int64 `json:"received"`

	// Whether WhatsApp keeps this number from starting new chats.
	Restricted bool `json:"restricted"`

	Sent int64 `json:"sent"`

	// Disconnected on purpose, until somebody connects it again.
	Stopped bool `json:"stopped"`

	// Messages that came without their words.
	Unreadable int64 `json:"unreadable"`

	// Messages in the queue.
	Waiting int64 `json:"waiting"`
}

// Fetch the chats, contacts, labels and settings of the phone again, when they went out of step.
type DeviceResync struct {
	// Only the changes since the last time, instead of everything.
	OnlyNew *bool `json:"only_new,omitempty"`
}

// How one device behaves. Send only the fields that change.
type DeviceSettings struct {
	// Let another number take over this device with its chats and history. Without it, WavePost unlinks the other number again, so the chats of two numbers never mix.
	AllowOtherNumber bool `json:"allow_other_number"`

	// For a number on the official API: the template at Meta that carries its login codes. Meta takes codes in no other message. It is of the category `AUTHENTICATION`, with a button that copies the code.
	CodeTemplate *CodeTemplate `json:"code_template"`

	// Fetch each file that arrives at once, when it has at most so many megabytes. 0 leaves it with WhatsApp until somebody opens it, and WhatsApp removes old files.
	FetchFilesMb int64 `json:"fetch_files_mb"`

	// Your own notes about this device, such as `{"branch": "Lisbon", "customer": 4711}`. WhatsApp never sees them.
	Fields map[string]any `json:"fields"`

	// How many days of earlier messages the phone hands over when the number is linked, up to 1095. 0 takes none, and left out WhatsApp chooses. It counts the next time the number is linked.
	HistoryDays *int64 `json:"history_days"`

	// How many megabytes of earlier messages the phone may hand over at most when the number is linked, up to 102400. Left out, WhatsApp chooses. It counts the next time the number is linked.
	HistoryMb *int64 `json:"history_mb"`

	// The picture beside that name. It counts the next time the number is linked. With `history_days` above 90 it is always the one of Windows.
	IconOnPhone Icon `json:"icon_on_phone"`

	IgnoreChannels bool `json:"ignore_channels"`

	// Do not store messages of groups, and send no webhooks for them.
	IgnoreGroups bool `json:"ignore_groups"`

	IgnoreStatuses bool `json:"ignore_statuses"`

	// For `important_via` on the official API: a template at Meta with one blank, which takes the whole text. Meta wants one for people who did not write to that number in the last 24 hours.
	ImportantTemplate *ImportantTemplate `json:"important_template"`

	// The device that carries the messages marked `important` while WhatsApp restricts this number or its phone is logged out: one on the official API, or one that hands its messages to your program, for SMS for example.
	ImportantVia *string `json:"important_via"`

	// Keep the words and the file of a message that its writer deletes for everyone. `deleted_at` says that it was deleted.
	KeepDeleted bool `json:"keep_deleted"`

	// Keep only so many of the newest messages in each chat. Older ones are removed once an hour. Without a number the settings of the server decide.
	KeepPerChat *int64 `json:"keep_per_chat"`

	// Show a preview of the first link in every text this number sends, also when the request does not ask for one.
	LinkPreviews bool `json:"link_previews"`

	// Send read receipts for every message that arrives.
	MarkRead bool `json:"mark_read"`

	// The name your phone shows for WavePost under Linked devices. It counts the next time the number is linked.
	NameOnPhone *string `json:"name_on_phone"`

	// New chats this device may start per day. When left out it grows with the age of the link: 20 on the first day, no limit after a month. 0 means no limit.
	NewChatsPerDay *int64 `json:"new_chats_per_day"`

	// New chats this device may start per minute. The server's setting counts when left out. 0 means no limit.
	NewChatsPerMinute *int64 `json:"new_chats_per_minute"`

	// This number only sends. What people write to it stays on the phone: it is not stored here, not told to your programs and sets off no rule. Receipts still come, and the words that end the blasts still work.
	OnlySend bool `json:"only_send"`

	// Whoever sends exactly one of these words gets blasts again.
	OptInWords []string `json:"opt_in_words"`

	// Sent once to a person who opts out.
	OptOutReply *string `json:"opt_out_reply"`

	// Whoever sends exactly one of these words gets no more blasts.
	OptOutWords []string `json:"opt_out_words"`

	// Mark a chat as read when this number writes in it, the way a phone does. People see then that you read them.
	ReadOnAnswer bool `json:"read_on_answer"`

	// How many times in a row WavePost opens a lost connection anew before it leaves the device stopped. 0 stops it at the first cut. Without a number it never gives up.
	ReconnectTries *int64 `json:"reconnect_tries"`

	// Files that are never fetched from WhatsApp, by ending or by type, such as `exe`, `apk` or `application/zip`.
	RefusedFiles []string `json:"refused_files"`

	// Sent to the caller after a declined call.
	RejectCallReply *string `json:"reject_call_reply"`

	// Decline every incoming call.
	RejectCalls bool `json:"reject_calls"`

	// Every so many hours the number sends a message to itself, which deletes itself again. When WhatsApp does not answer it, the connection is opened anew. 0 means never.
	SelfTestHours int64 `json:"self_test_hours"`

	// The hours in which this number writes to people who did not write in the last 24 hours. Outside of them such a message waits for the next opening. Answers go out at any time, and so does a message with `any_hour`.
	SendHours *HoursAnswer `json:"send_hours"`

	// Show this number as online all the time. Its phone stays silent for new messages then.
	ShowOnline bool `json:"show_online"`

	// Your own tags, to find and group your devices by, such as `north` or `test`.
	Tags []string `json:"tags"`

	// Seconds a number may be away before `device.disconnected` tells your programs. A cut that ends sooner stays quiet. 0 tells every cut at once.
	TellOfflineAfter int64 `json:"tell_offline_after"`
}

// One of workflow, completion, chat.
type DifyApp = string

type Directory struct {
	Channels []Channel `json:"channels"`

	// Pass it as `after` to read on. Nothing on the last page.
	Next *string `json:"next"`
}

// The answer of operations that have nothing to tell besides success.
type Done struct {
	Ok bool `json:"ok"`
}

// Everything stored about one person.
type Dossier struct {
	Calls []Call `json:"calls"`

	Contact *Contact `json:"contact"`

	// Newest first: the chat with this person, and what they wrote in groups.
	Messages []Message `json:"messages"`

	// Give it as `before` for the messages that come next. Missing at the end.
	Next *int64 `json:"next,omitempty"`

	// They asked for no more bulk messages.
	OptedOut bool `json:"opted_out"`

	Reactions []Mark `json:"reactions"`

	Votes []Mark `json:"votes"`
}

type Ended struct {
	// How many people get no more of it.
	Ended int64 `json:"ended"`
}

type Entry struct {
	// What it was done to: the id of a message, a group, a webhook and so on.
	About *string `json:"about"`

	// The address it came from.
	Address *string `json:"address"`

	// Unix seconds.
	At int64 `json:"at"`

	Device *string `json:"device"`

	// The code of the error. Nothing when it went well.
	Error *string `json:"error"`

	// The API key. Nothing for the login of the owner.
	Key *string `json:"key"`

	// Such as `messages.send`.
	Operation string `json:"operation"`

	// The name of the key at that time, or `owner`.
	Who string `json:"who"`
}

type Erased struct {
	Calls int64 `json:"calls"`

	// Events, and deliveries to webhooks, that named this person.
	Events int64 `json:"events"`

	Files int64 `json:"files"`

	Messages int64 `json:"messages"`

	Reactions int64 `json:"reactions"`

	Votes int64 `json:"votes"`
}

// Where a proxy leaves to the internet.
type Exit struct {
	Address string `json:"address"`

	// Two letters, such as `ID`.
	Country *string `json:"country"`
}

type ExportDevice struct {
	// Seals the file, with 12 characters or more. The file holds the keys of the number, so nobody may open it without this.
	Password string `json:"password"`

	// Take the files of its messages along.
	WithFiles *bool `json:"with_files,omitempty"`
}

// What every kind of message can carry besides its content.
type Extras struct {
	// The album this picture belongs to, and its place in it.
	Album []any `json:"album,omitempty"`

	// It goes out at once, also outside the sending hours of the device.
	AnyHour *bool `json:"any_hour,omitempty"`

	// Who can see a status update.
	Audience []Address `json:"audience,omitempty"`

	// A person wrote it, so the bots leave the chat to them.
	ByPerson *bool `json:"by_person,omitempty"`

	// The login code in its text. On the official API it goes out in a template for codes.
	Code *string `json:"code,omitempty"`

	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	Forwarded *bool `json:"forwarded,omitempty"`

	// The post of a channel that a forwarded message came from.
	FromChannel *FromChannel `json:"from_channel,omitempty"`

	// It goes into the status of the group, not into its chat.
	GroupStatus *bool `json:"group_status,omitempty"`

	// It goes through the device in `important_via` while this number is restricted or logged out.
	Important *bool `json:"important,omitempty"`

	MentionAll *bool `json:"mention_all,omitempty"`

	Mentions []Address `json:"mentions,omitempty"`

	// Where a received message came from.
	Origin *Origin `json:"origin,omitempty"`

	// Let the people who see a status update share it further.
	Reshare *bool `json:"reshare,omitempty"`

	// Decrypts the votes of a poll and the answers to an event.
	Secret *string `json:"secret,omitempty"`

	Style *Style `json:"style,omitempty"`

	// Show "typing" for this many seconds before it goes out.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// The device that carried it instead of this one.
	Via *string `json:"via,omitempty"`
}

type Fact struct {
	// Of a number: `connection`, `restriction`, `queue`, `messages`, `new_chats`, `whatsapp_limit`, `answers`, `self_test` or `webhooks`. Of the server: `disk`, `bucket`, `postgres`, `memory`, `numbers`, `faults`, `version`, `update`, `certificate`, `messages` or `webhooks`.
	About string `json:"about"`

	// The moment the text speaks of: since when, or until when for a restriction.
	At *int64 `json:"at"`

	// What to do about it. Nothing when it is fine.
	Next *string `json:"next"`

	State Mood `json:"state"`

	Text string `json:"text"`
}

type Facts struct {
	Animated *bool `json:"animated,omitempty"`

	Height *int64 `json:"height,omitempty"`

	// How many pages a document has.
	Pages *int64 `json:"pages,omitempty"`

	Seconds *int64 `json:"seconds,omitempty"`

	// SHA-256 of a received file, in base64.
	Sha256 *string `json:"sha256,omitempty"`

	Size int64 `json:"size"`

	// A small JPEG in base64.
	Thumbnail *string `json:"thumbnail,omitempty"`

	// 64 steps of loudness in base64.
	Waveform *string `json:"waveform,omitempty"`

	Width *int64 `json:"width,omitempty"`
}

// An update that was tried here and did not come up.
type Failed struct {
	// When the version before took over again.
	At int64 `json:"at"`

	Version string `json:"version"`
}

type FileLink struct {
	Until int64 `json:"until"`

	// Put it behind the address of your gateway. Whoever has it can read this one file, and nothing else.
	URL string `json:"url"`
}

// What a file is made fit for. One of image, video, audio, sticker, gif, video_note, voice.
type Fit = string

// The data endpoint for the flows of a device.
type FlowEndpoint struct {
	// Enter this as `endpoint_uri` of a flow. Without `gateway` in cloud.connect it is only the path.
	Address string `json:"address"`

	// `VALID` when Meta has this key and trusts it. `MISMATCH` when the number was registered again: set the endpoint once more.
	AtMeta *string `json:"at_meta"`

	ForwardURL *string `json:"forward_url"`

	// The key that Meta seals with.
	PublicKey *string `json:"public_key"`

	// Your address can check the header `X-Hub-Signature-256` with this word, like that of a webhook.
	Secret *string `json:"secret"`
}

type FlowEndpointWish struct {
	// Your address that says which screen comes next. It gets what the person filled in as JSON, and answers with `{"screen": "...", "data": {...}}`. Without it, this only answers Meta's checks.
	ForwardURL *string `json:"forward_url,omitempty"`

	// Your own RSA key of 2048 bits or more, as `openssl genpkey` writes it. One is made here when left out, and then it never leaves this server.
	PrivateKey *string `json:"private_key,omitempty"`
}

// A few messages that go to a person one after the other, until the person answers.
type FollowUp struct {
	Counts FollowUpCounts `json:"counts"`

	CreatedAt int64 `json:"created_at"`

	ID string `json:"id"`

	Name string `json:"name"`

	// 1 to 20 messages, in their order.
	Steps []FollowUpStepAnswer `json:"steps"`

	UpdatedAt int64 `json:"updated_at"`
}

// How many people stand where.
type FollowUpCounts struct {
	Answered int64 `json:"answered"`

	// WhatsApp accepted every message and the person has not answered.
	Completed int64 `json:"completed"`

	Failed int64 `json:"failed"`

	// Ended by you, or because the person wants no such messages.
	Stopped int64 `json:"stopped"`

	Total int64 `json:"total"`

	// More messages will go to them.
	Waiting int64 `json:"waiting"`
}

// Where one person stands in a follow-up.
type FollowUpPerson struct {
	Chat string `json:"chat"`

	EndedAt *int64 `json:"ended_at"`

	Error *string `json:"error"`

	MessageID *string `json:"message_id"`

	// For the next page: `before`.
	N int64 `json:"n"`

	// Their name, when it is known.
	Name *string `json:"name,omitempty"`

	NextAt *int64 `json:"next_at"`

	// Messages WhatsApp accepted.
	Sent int64 `json:"sent"`

	StartedAt int64 `json:"started_at"`

	// `waiting`, `answered`, `completed`, `stopped`, `opted_out` or `failed`.
	Status string `json:"status"`
}

type FollowUpStarted struct {
	// Were in the middle of it already. Nothing changed for them.
	Already int64 `json:"already"`

	// Why it could not start for somebody, at most 100 of them.
	Errors []RowError `json:"errors"`

	OptedOut int64 `json:"opted_out"`

	Started int64 `json:"started"`
}

type FollowUpStep struct {
	// Seconds after the message before it, or after the start. 86400 is a day.
	AfterSeconds int64 `json:"after_seconds"`

	// What to send. `{{name}}` becomes the value of the person.
	Content Content `json:"content"`
}

type FollowUpStepAnswer struct {
	// Seconds after the message before it, or after the start. 86400 is a day.
	AfterSeconds int64 `json:"after_seconds"`

	// What to send. `{{name}}` becomes the value of the person.
	Content ContentAnswer `json:"content"`
}

type Follower struct {
	ID string `json:"id"`

	Name *string `json:"name"`

	Role *string `json:"role"`
}

// One of system, bold, script, handwritten, serif, heavy, typewriter.
type Font = string

// The form of the events of a webhook. One of wavepost, evolution_api, waha, openwa, wuzapi, wuzapi_json, google_sheets.
type Form = string

type Found struct {
	Messages []Message `json:"messages"`

	// The names that are known of the chats and senders in this answer.
	Names map[string]string `json:"names"`

	NextBefore *int64 `json:"next_before"`

	// Only when you asked to count.
	Total *int64 `json:"total"`
}

type Found2 struct {
	Found bool `json:"found"`

	ID *string `json:"id"`

	IsBusiness bool `json:"is_business"`

	// This username is protected: ask its owner for the key and send it as `key`.
	NeedsKey bool `json:"needs_key"`

	Phone *string `json:"phone"`
}

type FromChannel struct {
	Channel string `json:"channel"`

	Name string `json:"name"`

	ServerID int64 `json:"server_id"`
}

// One of GET, POST, DELETE.
type GraphVerb = string

type Group struct {
	// Whether this number may write in the group.
	CanWrite *bool `json:"can_write,omitempty"`

	// The community this group belongs to.
	Community *string `json:"community"`

	CreatedAt *int64 `json:"created_at"`

	// The country of the phone number that made the group.
	CreatorCountry *string `json:"creator_country,omitempty"`

	DescribedAt *int64 `json:"described_at,omitempty"`

	Description *string `json:"description"`

	// People are named by WhatsApp's hidden ids instead of phone numbers.
	HidesNumbers *bool `json:"hides_numbers,omitempty"`

	ID string `json:"id"`

	// You asked for the details, and WhatsApp did not give them for this group.
	Incomplete *bool `json:"incomplete,omitempty"`

	// The announcement group of its community.
	IsAnnouncementGroup *bool `json:"is_announcement_group,omitempty"`

	IsCommunity bool `json:"is_community"`

	Name *string `json:"name"`

	// The rest is known only when you ask for one group, or for the details of all.
	NamedAt *int64 `json:"named_at,omitempty"`

	// Only for a new group: the people who are not in it, and why.
	NotAdded []Change `json:"not_added,omitempty"`

	Owner *string `json:"owner"`

	ParticipantCount *int64 `json:"participant_count"`

	// Left out in lists, unless you ask for the details.
	Participants []Participant `json:"participants,omitempty"`

	// Only behind an invite link: the address of the picture.
	PictureURL *string `json:"picture_url,omitempty"`

	// What this number is in the group: `member`, `admin` or `owner`.
	Role *string `json:"role,omitempty"`

	Settings *GroupState `json:"settings"`

	// Only for a new group: why a setting you asked for is not on.
	SettingsError *string `json:"settings_error,omitempty"`

	// WhatsApp closed this group.
	Suspended *bool `json:"suspended,omitempty"`
}

// Create a group. Whoever could not be added is named in `not_added`.
type GroupCreate struct {
	// Put the new group in this community.
	Community *Address `json:"community,omitempty"`

	// The words under the name of the group. Empty takes them away.
	Description *string `json:"description,omitempty"`

	// Messages disappear after this many seconds: 86400, 604800 or 7776000.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	// The name of the group.
	Name string `json:"name"`

	// The people to begin with. This number is in it by itself.
	Participants []Address `json:"participants,omitempty"`

	// The settings to begin with.
	Settings *GroupWishes `json:"settings,omitempty"`
}

// Join a group with an invite link.
type GroupJoin struct {
	// The link of the group, or the code at its end.
	Invite string `json:"invite"`
}

// Join a group with a private invitation that an admin sent to this number.
type GroupJoinPrivate struct {
	Admin Address `json:"admin"`

	// The code of the invitation, from the message with it.
	Code string `json:"code"`

	// When the invitation ends, from the message with it.
	ExpiresAt int64 `json:"expires_at"`

	Group Address `json:"group"`
}

type GroupState struct {
	ApproveMembers bool `json:"approve_members"`

	DisappearingSeconds *int64 `json:"disappearing_seconds"`

	MembersCanAdd *bool `json:"members_can_add"`

	MembersCanShareLink *bool `json:"members_can_share_link,omitempty"`

	OnlyAdminsEdit bool `json:"only_admins_edit"`

	OnlyAdminsSend bool `json:"only_admins_send"`
}

// Who writes in a group, and who never does.
type GroupStats struct {
	// Messages of people who have left the group.
	FromFormer int64 `json:"from_former"`

	ID string `json:"id"`

	// Everybody in the group now, the one who writes most first.
	Members []MemberStats `json:"members"`

	Name *string `json:"name"`

	// Those of them without a message in this time.
	Silent int64 `json:"silent"`

	Since int64 `json:"since"`
}

// The settings of a group that is about to be made. What you leave out stays as WhatsApp has it.
type GroupWishes struct {
	ApproveMembers *bool `json:"approve_members,omitempty"`

	MembersCanAdd *bool `json:"members_can_add,omitempty"`

	MembersCanShareLink *bool `json:"members_can_share_link,omitempty"`

	OnlyAdminsEdit *bool `json:"only_admins_edit,omitempty"`

	OnlyAdminsSend *bool `json:"only_admins_send,omitempty"`

	// New members can read earlier messages.
	ShareHistory *bool `json:"share_history,omitempty"`
}

// What to bring over.
type History struct {
	// 1 to 365, 3 when left out.
	Days *int64 `json:"days,omitempty"`

	// Leave pictures, videos, sounds and documents out. Their names are written instead.
	SkipFiles *bool `json:"skip_files,omitempty"`

	// Groups stay out of Chatwoot.
	SkipGroups *bool `json:"skip_groups,omitempty"`

	// Whose clock tells the days apart, such as `Europe/London`. UTC when left out.
	Timezone *string `json:"timezone,omitempty"`
}

type Hits struct {
	// Newest first.
	Messages []Message `json:"messages"`

	// The names that are known of the chats and senders in this answer.
	Names map[string]string `json:"names"`

	NextBefore *int64 `json:"next_before"`
}

// Opening hours on the clock of a place.
type Hours struct {
	// 0 or 7 is Sunday, 6 is Saturday. Every day when left out.
	Days []int64 `json:"days,omitempty"`

	// Such as `09:00`.
	From string `json:"from"`

	// Turns it around: every time but these hours. For an away message.
	Outside *bool `json:"outside,omitempty"`

	// Such as `Europe/London`.
	Timezone string `json:"timezone"`

	// Such as `17:00`. Earlier than `from` means the next morning.
	Until string `json:"until"`
}

// Opening hours on the clock of a place.
type HoursAnswer struct {
	// 0 or 7 is Sunday, 6 is Saturday. Every day when left out.
	Days []int64 `json:"days"`

	// Such as `09:00`.
	From string `json:"from"`

	// Turns it around: every time but these hours. For an away message.
	Outside bool `json:"outside"`

	// Such as `Europe/London`.
	Timezone string `json:"timezone"`

	// Such as `17:00`. Earlier than `from` means the next morning.
	Until string `json:"until"`
}

// What a phone shows beside a linked device. One of chrome, firefox, safari, edge, opera, mac, windows.
type Icon = string

type ImportDevice struct {
	// The id of the file, from `media.upload`.
	File string `json:"file"`

	// Another id for the device. It keeps its own when left out.
	ID *string `json:"id,omitempty"`

	// The password it was sealed with.
	Password string `json:"password"`

	// Connect at once. Send `false` while the number still runs in its old place: WhatsApp allows it in one at a time.
	Start *bool `json:"start,omitempty"`
}

// A template at Meta that holds a whole message in its one blank.
type ImportantTemplate struct {
	// The language of the template as Meta writes it, such as `en` or `pt_BR`.
	Language string `json:"language"`

	Name string `json:"name"`
}

type Incident struct {
	At int64 `json:"at"`

	// When WhatsApp wanted to end it.
	EndsAt *string `json:"ends_at"`

	// Whether it began. `false` when it was over.
	HeldBack bool `json:"held_back"`

	Reason *string `json:"reason"`
}

// What becomes of a call. The places are the names of its fields, such as `{{customer.phone}}` or `{{items.0.name}}`.
type Incoming struct {
	// The newest 10 calls, the newest first. Only when you read one incoming webhook.
	Calls []IncomingCall `json:"calls,omitempty"`

	// The message, with places in any of its texts.
	Content ContentAnswer `json:"content"`

	CreatedAt int64 `json:"created_at"`

	Device string `json:"device"`

	HasSecret bool `json:"has_secret"`

	ID string `json:"id"`

	// It cannot wait, such as a login code: it goes out at night too, and another way while the number is restricted.
	Important bool `json:"important"`

	// How the newest call went.
	Last *LastCall `json:"last"`

	// What you call it in lists.
	Name *string `json:"name"`

	// What tells one call from another, such as `{{id}}`. The same value sends once, as long as its message is kept.
	OnceBy *string `json:"once_by"`

	// Sends only when each of these fields has this value, such as `{"status": "paid"}`.
	OnlyWhen map[string]string `json:"only_when"`

	// Put the address of your gateway in front of it. Told only once, when it is made.
	Path *string `json:"path,omitempty"`

	// Refuses every call that is not signed with it: HMAC-SHA256 of the body, in hex or base64. A secret that starts with `whsec_` or `v1,whsec_` needs no header, because Supabase, Clerk and others all sign the same way with it.
	Secret *string `json:"secret"`

	// The header with the signature, such as `X-Shopify-Hmac-Sha256`, `X-WC-Webhook-Signature` or `X-Hub-Signature-256`.
	SignatureHeader *string `json:"signature_header"`

	// Who gets the message: a phone number, a group, or a place such as `{{customer.phone}}`. A place gives a phone number with its country code, and never a group.
	To string `json:"to"`
}

// A call that is kept, so that you see why it did not fit.
type IncomingCall struct {
	At int64 `json:"at"`

	// The code of the error, or the places that got no value.
	Error *string `json:"error"`

	// The fields it brought. A long value is cut at 80 characters.
	Fields map[string]string `json:"fields"`

	// The places of the message that got no value.
	Missing []string `json:"missing"`

	// How many more fields it brought than are kept.
	More int64 `json:"more"`

	// `sent`, `skipped` or `failed`.
	State string `json:"state"`

	// Made with `incoming.test`.
	Test bool `json:"test"`
}

type IncomingTried struct {
	// The id of the message, or nothing when `only_when` does not fit.
	Message *string `json:"message"`
}

// What becomes of a call. The places are the names of its fields, such as `{{customer.phone}}` or `{{items.0.name}}`.
type IncomingWish struct {
	// The message, with places in any of its texts.
	Content Content `json:"content"`

	// It cannot wait, such as a login code: it goes out at night too, and another way while the number is restricted.
	Important *bool `json:"important,omitempty"`

	// What you call it in lists.
	Name *string `json:"name,omitempty"`

	// What tells one call from another, such as `{{id}}`. The same value sends once, as long as its message is kept.
	OnceBy *string `json:"once_by,omitempty"`

	// Sends only when each of these fields has this value, such as `{"status": "paid"}`.
	OnlyWhen map[string]string `json:"only_when,omitempty"`

	// Refuses every call that is not signed with it: HMAC-SHA256 of the body, in hex or base64. A secret that starts with `whsec_` or `v1,whsec_` needs no header, because Supabase, Clerk and others all sign the same way with it.
	Secret *string `json:"secret,omitempty"`

	// The header with the signature, such as `X-Shopify-Hmac-Sha256`, `X-WC-Webhook-Signature` or `X-Hub-Signature-256`.
	SignatureHeader *string `json:"signature_header,omitempty"`

	// Who gets the message: a phone number, a group, or a place such as `{{customer.phone}}`. A place gives a phone number with its country code, and never a group.
	To string `json:"to"`
}

type InstallPlugin struct {
	// The only device it hears and uses. `*`, or nothing, for all of them.
	Device *string `json:"device,omitempty"`

	// The id of a plugin from `plugins.catalog`.
	From *string `json:"from,omitempty"`

	// What it may do. `read` and `send` when you leave this out.
	Permissions []Scope `json:"permissions,omitempty"`

	// Values for its fields, by name.
	Settings map[string]any `json:"settings,omitempty"`

	// Or the plugin itself: one JavaScript file.
	Source *string `json:"source,omitempty"`
}

type Invite struct {
	Link string `json:"link"`
}

type JoinRequest struct {
	ID string `json:"id"`

	RequestedAt *int64 `json:"requested_at"`
}

type Joined struct {
	Group string `json:"group"`

	// True when an admin has to approve first.
	Waiting bool `json:"waiting"`
}

type Key struct {
	// The only addresses it works from, such as `203.0.113.7` or `10.0.0.0/8`. Empty means all.
	Addresses []string `json:"addresses,omitempty"`

	CreatedAt int64 `json:"created_at"`

	// The only devices this key may use. `shop-*` stands for all whose id begins so. Empty means all.
	Devices []string `json:"devices"`

	ExpiresAt *int64 `json:"expires_at"`

	ID string `json:"id"`

	LastUsedAt *int64 `json:"last_used_at,omitempty"`

	// What it may send, for a key that may not send everything.
	Limits *LimitsAnswer `json:"limits"`

	Name string `json:"name"`

	Permissions []Scope `json:"permissions"`

	// So many requests a minute at most. The next one gets 429 and how long to wait.
	RequestsPerMinute *int64 `json:"requests_per_minute,omitempty"`
}

// One of text, number, yes_no, secret, choice, zone, days, dates, time, group, url.
type Kind = string

type Label struct {
	Chats []string `json:"chats"`

	Color *int64 `json:"color"`

	ID string `json:"id"`

	// `custom` for your own ones. `predefined`, `favorites`, `groups`, `unread` and `other` come from WhatsApp.
	Kind string `json:"kind"`

	Name string `json:"name"`

	// Its place in the list on the phone.
	Order *int64 `json:"order"`
}

// One of en, id, pt, es.
type Language = string

type Last struct {
	At int64 `json:"at"`

	Error *string `json:"error"`

	// `delivered`, `waiting` or `failed`.
	State string `json:"state"`

	Status *int64 `json:"status"`
}

// Nothing of what was sent, because that is about a person.
type LastCall struct {
	At int64 `json:"at"`

	// The code of the error, or the places that got no value.
	Error *string `json:"error"`

	// `sent`, `skipped` or `failed`.
	State string `json:"state"`
}

type Limits struct {
	// Each message waits until a person approves it.
	Approval *bool `json:"approval,omitempty"`

	// The only hours in which it may send.
	Hours *Hours `json:"hours,omitempty"`

	// At most this many messages in 24 hours.
	MessagesPerDay *int64 `json:"messages_per_day,omitempty"`

	// The only people and groups this key may write to. Everyone when left out.
	OnlyTo []Address `json:"only_to,omitempty"`
}

type LimitsAnswer struct {
	// Each message waits until a person approves it.
	Approval bool `json:"approval"`

	// The only hours in which it may send.
	Hours *HoursAnswer `json:"hours"`

	// At most this many messages in 24 hours.
	MessagesPerDay *int64 `json:"messages_per_day"`

	// The only people and groups this key may write to. Everyone when left out.
	OnlyTo []Address `json:"only_to"`
}

type Line struct {
	// Unix seconds.
	At int64 `json:"at"`

	// `warn` or `error`.
	Level string `json:"level"`

	Text string `json:"text"`

	// How often it came in a row.
	Times int64 `json:"times"`
}

type Link struct {
	Link string `json:"link"`
}

type LinkPage struct {
	CreatedAt int64 `json:"created_at"`

	Device string `json:"device"`

	ExpiresAt int64 `json:"expires_at"`

	// When a number was linked with it. The link is used up then.
	LinkedAt *int64 `json:"linked_at"`

	Name *string `json:"name"`

	// Put the address of your gateway in front of it. Told only once, when the link is made.
	Path *string `json:"path,omitempty"`

	TriesLeft int64 `json:"tries_left"`
}

// Which groups were linked or unlinked.
type Linked struct {
	Failed []string `json:"failed"`

	Groups []string `json:"groups"`
}

// A phone, a computer or a program that uses this number.
type LinkedDevice struct {
	// 0 is the phone. WhatsApp counts the others up and never uses a number again.
	Number int64 `json:"number"`

	Phone bool `json:"phone"`

	// This gateway.
	This bool `json:"this"`
}

type ListRow struct {
	Description *string `json:"description,omitempty"`

	// Comes back in the webhook when someone picks this row.
	ID string `json:"id"`

	Title string `json:"title"`
}

type ListSection struct {
	Rows []ListRow `json:"rows"`

	Title *string `json:"title,omitempty"`
}

type ListSectionAnswer struct {
	Rows []ListRow `json:"rows"`

	Title string `json:"title"`
}

// A proxy of the shared list and who goes through it.
type Listed struct {
	AddedAt *int64 `json:"added_at"`

	// Without its name and password.
	Address string `json:"address"`

	Devices []string `json:"devices"`

	// It stands in `WAVEPOST_PROXY`, so only a restart with other settings takes it away.
	FromEnvironment bool `json:"from_environment"`

	ID string `json:"id"`

	// So many numbers go through it at most. When every proxy is full, the numbers that are left go through the emptiest one all the same, and never without a proxy.
	Most *int64 `json:"most"`
}

// Turns voice messages into text before the bot gets them.
type Listen struct {
	// Never shown again. Left out, the key of the bot counts when both are the same server.
	Key *string `json:"key,omitempty"`

	// Such as `id`. Found by itself when left out.
	Language *string `json:"language,omitempty"`

	// `whisper-1` when left out.
	Model *string `json:"model,omitempty"`

	// A server with `/audio/transcriptions`, such as OpenAI, Groq or your own Whisper. `https://api.openai.com/v1` when left out.
	URL *string `json:"url,omitempty"`
}

// Turns voice messages into text before the bot gets them.
type ListenAnswer struct {
	// Never shown again. Left out, the key of the bot counts when both are the same server.
	Key *string `json:"key"`

	// Such as `id`. Found by itself when left out.
	Language *string `json:"language"`

	// `whisper-1` when left out.
	Model *string `json:"model"`

	// A server with `/audio/transcriptions`, such as OpenAI, Groq or your own Whisper. `https://api.openai.com/v1` when left out.
	URL *string `json:"url"`
}

// The call a device is in, or the last one it was in.
type LiveCall struct {
	AnsweredAt *int64 `json:"answered_at"`

	// Opens the sound socket once, for clients that cannot send an API key. Only in the answer that starts the call.
	AudioToken *string `json:"audio_token,omitempty"`

	// `incoming` or `outgoing`.
	Direction string `json:"direction"`

	EndedAt *int64 `json:"ended_at"`

	ID string `json:"id"`

	Muted bool `json:"muted"`

	Peer string `json:"peer"`

	// The other side muted their microphone.
	PeerMuted bool `json:"peer_muted"`

	// A file is playing.
	Playing bool `json:"playing"`

	// Why it ended: `hung_up`, `peer_hung_up`, `declined`, `no_answer`, `no_media`, `file_ended`, `socket_closed` or `failed`.
	Reason *string `json:"reason"`

	// Frames of 60 ms that arrived.
	ReceivedFrames int64 `json:"received_frames"`

	ReceivedPictures int64 `json:"received_pictures"`

	Recording bool `json:"recording"`

	// The finished recording, a stored file.
	RecordingID *string `json:"recording_id"`

	// Something louder than silence was heard in either direction.
	SoundHeard bool `json:"sound_heard"`

	StartedAt int64 `json:"started_at"`

	State State `json:"state"`

	Video bool `json:"video"`

	VideoToken *string `json:"video_token,omitempty"`
}

type LiveChannel struct {
	Channel string `json:"channel"`

	// Why WhatsApp refused the last time.
	Error *string `json:"error"`

	// When WhatsApp last agreed. Nothing before the first time.
	RenewedAt *int64 `json:"renewed_at"`

	// When this server asks again.
	RenewsAt int64 `json:"renews_at"`

	Since int64 `json:"since"`
}

// A reaction or a vote.
type Mark struct {
	At int64 `json:"at"`

	Message string `json:"message"`

	// The emoji, or the chosen options.
	Value string `json:"value"`
}

// One of starts_with, contains, exact, pattern.
type Match = string

// A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself.
type Media struct {
	Base64 *string `json:"base64,omitempty"`

	ID *string `json:"id,omitempty"`

	// Found from the file itself when left out.
	Mime *string `json:"mime,omitempty"`

	// The file name people see.
	Name *string `json:"name,omitempty"`

	URL *string `json:"url,omitempty"`

	// A file of this computer. It is uploaded by itself.
	Path string `json:"-"`

	// The file itself. It is uploaded by itself.
	Bytes []byte `json:"-"`
}

// A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself.
type MediaAnswer struct {
	Base64 *string `json:"base64,omitempty"`

	// What the gateway found out about the file.
	Facts *Facts `json:"facts,omitempty"`

	ID *string `json:"id,omitempty"`

	// Found from the file itself when left out.
	Mime *string `json:"mime,omitempty"`

	// The file name people see.
	Name *string `json:"name,omitempty"`

	URL *string `json:"url,omitempty"`
}

type MemberStats struct {
	ID string `json:"id"`

	// Their newest message here, also from before that time. Empty when WavePost has none.
	LastAt *int64 `json:"last_at"`

	// Messages in this time.
	Messages int64 `json:"messages"`

	Name *string `json:"name"`

	Phone *string `json:"phone"`

	// `member`, `admin` or `owner`.
	Role string `json:"role"`
}

type Message struct {
	// For a status: how many people it was sent to.
	Audience *int64 `json:"audience,omitempty"`

	Chat string `json:"chat"`

	// WhatsApp's hidden id of the person in this chat, when it is known. Only on one message at a time.
	ChatLid *string `json:"chat_lid,omitempty"`

	// Everything in the message, in the shape the send operations take.
	Content *ContentAnswer `json:"content"`

	CreatedAt int64 `json:"created_at"`

	// Set when it was deleted for everyone. Its content is gone then.
	DeletedAt *int64 `json:"deleted_at,omitempty"`

	DeviceID string `json:"device_id"`

	EditedAt *int64 `json:"edited_at,omitempty"`

	Error *string `json:"error"`

	ErrorCode *string `json:"error_code"`

	FromMe bool `json:"from_me"`

	ID string `json:"id"`

	// The type of `content`, such as `text`, `image` or `poll`.
	Kind string `json:"kind"`

	Mentions []Address `json:"mentions,omitempty"`

	// Your own data from the request that sent it.
	Metadata any `json:"metadata,omitempty"`

	// For a received message: the ad, the album or the message it came from.
	Origin *Origin `json:"origin,omitempty"`

	// The messages of an album.
	Parts []string `json:"parts,omitempty"`

	// Who reacted to it, and with what.
	Reactions []Reaction `json:"reactions,omitempty"`

	ReplyTo *string `json:"reply_to"`

	SendAt *int64 `json:"send_at,omitempty"`

	Sender *string `json:"sender"`

	// `queued`, `sending`, `accepted`, `delivered`, `read` or `failed`.
	State string `json:"state"`

	// The text, the caption or the question.
	Text *string `json:"text"`

	UpdatedAt int64 `json:"updated_at"`

	// The device that carried it, when it went another way than through this number.
	Via *string `json:"via,omitempty"`

	// What it was written on, as far as its id tells: `android`, `iphone`, `web` or `desktop`.
	WrittenOn *string `json:"written_on,omitempty"`
}

type Metrics struct {
	// Only when files are kept in a bucket.
	Bucket *BucketMetrics `json:"bucket,omitempty"`

	Devices []DeviceMetrics `json:"devices"`

	// Faults in WavePost since the start. The log names the place of each.
	Faults int64 `json:"faults"`

	// Only when a copy goes to MySQL or MariaDB.
	Mysql *MirrorMetrics `json:"mysql,omitempty"`

	// Only when a copy goes to PostgreSQL.
	Postgres *MirrorMetrics `json:"postgres,omitempty"`

	Requests RequestMetrics `json:"requests"`

	StartedAt int64 `json:"started_at"`

	System SystemMetrics `json:"system"`

	UptimeSeconds int64 `json:"uptime_seconds"`

	Version string `json:"version"`

	Webhooks WebhookMetrics `json:"webhooks"`
}

type MirrorMetrics struct {
	// Why the last attempt failed. Missing while all is well.
	Error *string `json:"error,omitempty"`

	// Changed rows that are not in the copy yet.
	Waiting int64 `json:"waiting"`
}

// One of good, attention, stopped.
type Mood = string

type NewBlast struct {
	// Leave out numbers that are not on WhatsApp instead of trying them.
	CheckNumbers *bool `json:"check_numbers,omitempty"`

	// Every text in it may hold places such as `{{name}}`. `{{phone}}` always works.
	Content Content `json:"content"`

	// A table with a header line. The column `phone` is needed, every other column fills the place of its name.
	Csv *string `json:"csv,omitempty"`

	// The follow-up that starts for each person who got the message. Its first wait begins then.
	FollowUp *string `json:"follow_up,omitempty"`

	// The pause between two people, 1 to 86400. 5 when left out. Some variation is added.
	IntervalSeconds *int64 `json:"interval_seconds,omitempty"`

	// Everyone in the chats with one of these labels, by id or name, beside the people named here. `{{name}}` is the name you know them by.
	Labels []string `json:"labels,omitempty"`

	// What you call the blast in lists.
	Name string `json:"name"`

	// The people, or use `csv`.
	Recipients []Person `json:"recipients,omitempty"`

	// Or a tab of a Google Sheet that is connected with a webhook. It is read once, now.
	Sheet *SheetTab `json:"sheet,omitempty"`

	// Ids of earlier blasts. Whoever got one of them, or is still in its line, is left out of this one.
	SkipBlasts []string `json:"skip_blasts,omitempty"`

	// Unix time in seconds. Starts now when left out.
	StartsAt *int64 `json:"starts_at,omitempty"`
}

type NewChatDay struct {
	Answered int64 `json:"answered"`

	// Such as `2026-12-27`.
	Day string `json:"day"`

	Started int64 `json:"started"`
}

// How WhatsApp itself limits the new chats of a number. Chats that exist are never part of it.
type NewChatLimit struct {
	// New chats allowed until `renews_at`.
	Allowed *int64 `json:"allowed"`

	// WhatsApp counts the new chats of this number. Many numbers have no such limit.
	Counted bool `json:"counted"`

	// WhatsApp refuses new chats of this number right now.
	HeldBack bool `json:"held_back"`

	// The word WhatsApp uses for the reason.
	HeldBackReason *string `json:"held_back_reason"`

	HeldBackUntil *int64 `json:"held_back_until"`

	Left *int64 `json:"left"`

	RenewsAt *int64 `json:"renews_at"`

	Used *int64 `json:"used"`

	// How far WhatsApp went with its warnings.
	Warning *NewChatWarning `json:"warning"`
}

// One of first, second, used_up.
type NewChatWarning = string

// The people a number wrote to first, which is what WhatsApp watches.
type NewChats struct {
	// The most that WavePost allows in 24 hours now. Nothing means no limit.
	AllowedPerDay *int64 `json:"allowed_per_day"`

	AllowedPerMinute *int64 `json:"allowed_per_minute"`

	// Each day in UTC, the newest first. Days without any are left out.
	Days []NewChatDay `json:"days"`

	// When WhatsApp held new chats back, or let them through again, the newest first.
	Incidents []Incident `json:"incidents"`

	// In the last 24 hours, without an answer so far.
	UnansweredToday int64 `json:"unanswered_today"`
}

type NewCloudTemplate struct {
	// Let Meta put it into another category in place of refusing it.
	AllowCategoryChange *bool `json:"allow_category_change,omitempty"`

	// `MARKETING`, `UTILITY` or `AUTHENTICATION`.
	Category string `json:"category"`

	// Its parts, in Meta's own form: `[{"type": "BODY", "text": "Hi {{1}}", "example": {"body_text": [["Ben"]]}}]`.
	Components []any `json:"components"`

	// Such as `id` or `en_US`.
	Language string `json:"language"`

	// Small letters, digits and `_`.
	Name string `json:"name"`

	// `NAMED` when the fields have names, such as `{{order}}`. Numbers, such as `{{1}}`, when left out.
	ParameterFormat *string `json:"parameter_format,omitempty"`
}

type NewCode struct {
	// Also give a picture: `PNG` or `SVG`. `PNG` when left out.
	Picture *string `json:"picture,omitempty"`

	// What stands in the chat before the person sends it.
	Text string `json:"text"`
}

type NewFile struct {
	File Media `json:"file"`
}

type NewFlow struct {
	// Such as `SIGN_UP`, `APPOINTMENT_BOOKING`, `CONTACT_US`, `SURVEY` or `OTHER`.
	Categories []string `json:"categories"`

	// Begin with a copy of this flow.
	CopyOf *string `json:"copy_of,omitempty"`

	// Where phones ask for the next screen. `cloud.flow_endpoint` shows the address of WavePost for it.
	EndpointUri *string `json:"endpoint_uri,omitempty"`

	// Its screens, in Meta's Flow JSON. They can come later, with `cloud.set_flow_json`.
	Json any `json:"json,omitempty"`

	// What you call the flow. Customers do not see it.
	Name string `json:"name"`

	// Publish it at once. Its screens have to be free of errors for that.
	Publish *bool `json:"publish,omitempty"`
}

// A few messages that go to a person one after the other, until the person answers.
type NewFollowUp struct {
	// What you call the follow-up in lists.
	Name string `json:"name"`

	// 1 to 20 messages, in their order.
	Steps []FollowUpStep `json:"steps"`
}

type NewId struct {
	ID string `json:"id"`
}

type NewKey struct {
	// The only addresses it works from, such as `203.0.113.7` or `10.0.0.0/8`. Empty means all.
	Addresses []string `json:"addresses,omitempty"`

	CreatedAt int64 `json:"created_at"`

	// The only devices this key may use. `shop-*` stands for all whose id begins so. Empty means all.
	Devices []string `json:"devices"`

	ExpiresAt *int64 `json:"expires_at"`

	ID string `json:"id"`

	LastUsedAt *int64 `json:"last_used_at,omitempty"`

	// What it may send, for a key that may not send everything.
	Limits *LimitsAnswer `json:"limits"`

	Name string `json:"name"`

	Permissions []Scope `json:"permissions"`

	// So many requests a minute at most. The next one gets 429 and how long to wait.
	RequestsPerMinute *int64 `json:"requests_per_minute,omitempty"`

	// Shown once. Only a hash is stored.
	Secret string `json:"secret"`
}

type NewLinkPage struct {
	// How long the link works, from 1 to 168 hours. 24 when you leave it out.
	Hours *int64 `json:"hours,omitempty"`

	// Who asks for the number, such as the name of your company. The page shows it.
	Name *string `json:"name,omitempty"`

	// How many times somebody may ask for codes, from 1 to 20. 5 when you leave it out.
	Tries *int64 `json:"tries,omitempty"`
}

// A login code to send. WavePost makes the code itself.
type NewLoginCode struct {
	// The name of your app, for the text.
	App *string `json:"app,omitempty"`

	// How many digits, 4 to 8. 6 when left out.
	Digits *int64 `json:"digits,omitempty"`

	// How long it works, 1 to 60 minutes. 5 when left out.
	Minutes *int64 `json:"minutes,omitempty"`

	// Your own text, in any language, with `{{code}}` in it. `{{app}}` and `{{minutes}}` are filled in too. From a number on the official API people get the words of Meta's template in its place.
	Text *string `json:"text,omitempty"`

	// The phone number with its country code.
	To Address `json:"to"`
}

// One time a business is open, as it is asked for.
type NewOpening struct {
	// Minutes after midnight. Only for `specific_hours`.
	Closes *int64 `json:"closes,omitempty"`

	// `mon` to `sun`.
	Day string `json:"day"`

	// `specific_hours`, `open_24h` or `appointment_only`.
	Mode string `json:"mode"`

	// Minutes after midnight. Only for `specific_hours`.
	Opens *int64 `json:"opens,omitempty"`
}

// A piece of WhatsApp's own protocol.
type Node struct {
	Attrs map[string]string `json:"attrs,omitempty"`

	// Bytes inside as base64, in place of pieces.
	Base64 *string `json:"base64,omitempty"`

	// The pieces inside.
	Children []Node `json:"children,omitempty"`

	// Such as `iq` or `presence`.
	Tag string `json:"tag"`

	// A text inside, in place of pieces.
	Text *string `json:"text,omitempty"`
}

type NodeAnswer struct {
	// What WhatsApp answered, for an `iq`.
	Answer *Node `json:"answer"`

	// The id it was sent with.
	ID *string `json:"id"`
}

// What happens when the person does not answer.
type Nudge struct {
	AfterMinutes *int64 `json:"after_minutes,omitempty"`

	// Given to the bot as if the person had written it, so that a flow goes on.
	TellBot *string `json:"tell_bot,omitempty"`

	// Sent to the person.
	Text *string `json:"text,omitempty"`
}

// What happens when the person does not answer.
type NudgeAnswer struct {
	AfterMinutes int64 `json:"after_minutes"`

	// Given to the bot as if the person had written it, so that a flow goes on.
	TellBot *string `json:"tell_bot"`

	// Sent to the person.
	Text *string `json:"text"`
}

type Offer struct {
	// Use the saved key of this bot, when you leave the key out.
	Bot *string `json:"bot,omitempty"`

	// A service of the type `openai`. Its `model` may be left out.
	Service Service `json:"service"`
}

// A label as it stands next to a chat.
type OnChat struct {
	Color *int64 `json:"color"`

	ID string `json:"id"`

	Name string `json:"name"`
}

// One of chat, responses.
type OpenaiApi = string

type Opening struct {
	Closes *int64 `json:"closes"`

	// `mon` to `sun`.
	Day string `json:"day"`

	// `specific_hours`, `open_24h` or `appointment_only`.
	Mode string `json:"mode"`

	// Minutes after midnight.
	Opens *int64 `json:"opens"`
}

type OptOut struct {
	At int64 `json:"at"`

	Chat string `json:"chat"`

	// `message` when the person asked for it, `api` when you set it.
	Source string `json:"source"`
}

type Order struct {
	CreatedAt *int64 `json:"created_at"`

	Lines []OrderLine `json:"lines"`

	Subtotal *Price `json:"subtotal"`

	Total *Price `json:"total"`
}

type OrderLine struct {
	ID *string `json:"id"`

	Name *string `json:"name"`

	Price *Price `json:"price"`

	Quantity *int64 `json:"quantity"`
}

// How far an order is. One of pending, processing, partially_shipped, shipped, completed, canceled.
type OrderStep = string

// Where a received message came from and what it belongs to. The names are those of GOWA's webhooks.
type Origin struct {
	// How many pictures and videos follow, on the message that opens an album.
	Album *AlbumSize `json:"album,omitempty"`

	// The message that opened the album this picture is in.
	AlbumID *string `json:"album_id,omitempty"`

	// On an answer of Meta AI, which grows while it is written: `false` while more words follow, `true` when it is whole.
	Complete *bool `json:"complete,omitempty"`

	// The way into the chat, such as `entry_point_conversion_source` and `entry_point_conversion_app`.
	Conversion map[string]any `json:"conversion,omitempty"`

	// Seconds until it disappears.
	Expiration *int64 `json:"expiration,omitempty"`

	Forwarded *bool `json:"forwarded,omitempty"`

	// How many times it was forwarded.
	ForwardingScore *int64 `json:"forwarding_score,omitempty"`

	// It was posted in the status of the group, not written in its chat.
	GroupStatus *bool `json:"group_status,omitempty"`

	// The picture that this short video belongs to: a live or motion photo comes as two messages.
	MotionOf *string `json:"motion_of,omitempty"`

	// The text it answers.
	QuotedBody *string `json:"quoted_body,omitempty"`

	// What kind of message the answered one was, such as `image`. A picture without words has nothing else to show.
	QuotedType *string `json:"quoted_type,omitempty"`

	// The Meta ad that started the chat: `ctwa_clid`, `source_id`, `source_url`, `source_app`, `ad_title`, `ad_body` and more.
	Referral map[string]any `json:"referral,omitempty"`

	RepliedToSender *string `json:"replied_to_sender,omitempty"`

	// It answers a status, not a message in the chat.
	RepliedToStatus *bool `json:"replied_to_status,omitempty"`

	// The number of a post in a channel. Its file, its counts and the posts before it are asked for with it.
	ServerID *int64 `json:"server_id,omitempty"`
}

// The bucket of a device, without its secret.
type OwnBucket struct {
	Bucket *string `json:"bucket"`

	Endpoint *string `json:"endpoint"`

	// Why the last copy failed. Missing while all is well.
	Error *string `json:"error,omitempty"`

	// How many files went there so far.
	Files int64 `json:"files"`

	KeyID *string `json:"key_id"`

	Prefix *string `json:"prefix"`

	Region *string `json:"region"`

	// Files of messages since this moment are copied.
	Since *int64 `json:"since"`
}

type Page struct {
	// Newest first.
	Entries []Entry `json:"entries"`

	NextBefore *int64 `json:"next_before"`
}

type PairCode struct {
	// Type it on the phone under Linked devices, Link with phone number.
	Code string `json:"code"`
}

type Participant struct {
	ID string `json:"id"`

	// The label that stands next to this person in the group.
	Label *string `json:"label,omitempty"`

	Lid *string `json:"lid"`

	Phone *string `json:"phone"`

	// `member`, `admin` or `owner`.
	Role string `json:"role"`

	Username *string `json:"username"`
}

// What `navigator.credentials.get()` gave, with its bytes in base64url.
type PasskeyAnswer struct {
	// The id of the message, from the answer to sending it or from an event.
	ID string `json:"id"`

	// As the browser gives it.
	RawId string `json:"rawId"`

	// As the browser gives it.
	Response PasskeyProof `json:"response"`

	// As the browser gives it: `public-key`.
	Type string `json:"type"`
}

type PasskeyProof struct {
	AuthenticatorData string `json:"authenticatorData"`

	ClientDataJSON string `json:"clientDataJSON"`

	Signature string `json:"signature"`

	UserHandle *string `json:"userHandle,omitempty"`
}

// Where linking with a passkey stands.
type PasskeyStep struct {
	// The options for `navigator.credentials.get()` in the browser, on a page of web.whatsapp.com.
	Challenge any `json:"challenge"`

	// Compare it with the phone.
	Code *string `json:"code"`

	// Why the last try failed.
	Error *string `json:"error"`

	// True when WhatsApp needs no comparison.
	SkipCode bool `json:"skip_code"`

	// `none`, `awaiting_response` or `awaiting_confirmation`.
	Status string `json:"status"`
}

type Pause struct {
	// What went wrong the last time.
	Error string `json:"error"`

	// When it is tried again.
	NextAt int64 `json:"next_at"`

	Since int64 `json:"since"`
}

// One way to pay a bill.
type Pay struct {
	Key *string `json:"key,omitempty"`

	KeyType *PixKind `json:"key_type,omitempty"`

	Name *string `json:"name,omitempty"`

	// One of pix, pix_code, link, boleto, other.
	Type string `json:"type"`

	Code *string `json:"code,omitempty"`

	URL *string `json:"url,omitempty"`

	Number *string `json:"number,omitempty"`

	Settings any `json:"settings,omitempty"`
}

type Period struct {
	// When it began, in Unix seconds.
	At int64 `json:"at"`

	Received int64 `json:"received"`

	Sent int64 `json:"sent"`
}

type Person struct {
	To string `json:"to"`

	// Values for the places in the message, such as `{"name": "Ana"}`.
	Variables map[string]string `json:"variables,omitempty"`
}

type PersonAnswer struct {
	About *string `json:"about"`

	BusinessName *string `json:"business_name"`

	// The numbers of the linked devices. 0 is the phone.
	DeviceNumbers []int64 `json:"device_numbers"`

	// How many devices this account uses.
	Devices int64 `json:"devices"`

	ID string `json:"id"`

	IsBusiness bool `json:"is_business"`

	Lid *string `json:"lid"`

	Phone *string `json:"phone"`

	PictureID *string `json:"picture_id"`

	Username *string `json:"username"`

	// How far WhatsApp vouches for the name of a business: `high` or `low`. Nothing when it does not say.
	VerifiedLevel *string `json:"verified_level,omitempty"`
}

type Phone struct {
	// The number to link, with country code.
	Phone string `json:"phone"`
}

type Picture struct {
	ID *string `json:"id"`

	// Why there is no address: `none` or `hidden`.
	Reason *string `json:"reason,omitempty"`

	// Nothing when there is no picture, or when privacy settings hide it. `reason` says which of the two.
	URL *string `json:"url"`
}

type Pin struct {
	// 6 digits. Meta asks for them whenever this number is registered again.
	Pin string `json:"pin"`
}

// What a Pix key is. One of cpf, cnpj, email, phone, random.
type PixKind = string

type Place struct {
	Address *string `json:"address,omitempty"`

	Latitude float64 `json:"latitude"`

	Longitude float64 `json:"longitude"`

	Name *string `json:"name,omitempty"`
}

// What to send and when.
type Plan struct {
	// A bot begins a conversation at that time, in place of a message.
	Bot *Begin `json:"bot,omitempty"`

	// What to send. Leave it out when a bot begins instead.
	Content *Content `json:"content,omitempty"`

	// For a monthly repeat, 1 to 31. A shorter month uses its last day.
	DayOfMonth *int64 `json:"day_of_month,omitempty"`

	// No more after this moment, in Unix seconds.
	EndsAt *int64 `json:"ends_at,omitempty"`

	Extras *Extras `json:"extras,omitempty"`

	// The first time, in Unix seconds.
	FirstAt int64 `json:"first_at"`

	// Stop after this many messages.
	Most *int64 `json:"most,omitempty"`

	// Your own name for it.
	Name *string `json:"name,omitempty"`

	// How often it goes out again. Without it, once.
	Repeat *Repeat `json:"repeat,omitempty"`

	// The clock the repeats follow, such as `Europe/London`. Summer time is taken into account. UTC when left out.
	Timezone *string `json:"timezone,omitempty"`

	To Destination `json:"to"`

	// For a weekly repeat: 0 or 7 is Sunday, 6 is Saturday. The day of `first_at` when left out.
	Weekdays []int64 `json:"weekdays,omitempty"`
}

// What a plugin says about itself.
type Plugin struct {
	About string `json:"about"`

	CreatedAt int64 `json:"created_at"`

	// The only device it hears and uses. Nothing for all of them.
	Device *string `json:"device"`

	// The events it hears, with `message.*` for a group of them.
	Events []string `json:"events"`

	Fields []PluginField `json:"fields"`

	ID string `json:"id"`

	// Why its last run failed. Nothing once a run ends well again, or after its settings changed.
	LastError *string `json:"last_error"`

	LastErrorAt *int64 `json:"last_error_at"`

	LastSentAt *int64 `json:"last_sent_at"`

	Name string `json:"name"`

	Paused bool `json:"paused"`

	// Why WavePost paused it. Nothing when you did.
	PausedBecause *string `json:"paused_because"`

	// What it may do.
	Permissions []Scope `json:"permissions"`

	// The secrets that are filled in, by name.
	Secrets []string `json:"secrets"`

	// How many messages it has sent since it was installed.
	Sent int64 `json:"sent"`

	// Without the secrets.
	Settings map[string]any `json:"settings"`

	// Of its source.
	Sha256 string `json:"sha256"`

	UpdatedAt int64 `json:"updated_at"`

	Version string `json:"version"`

	// The settings that have to be filled in before it does anything.
	WaitsFor []string `json:"waits_for"`
}

// One setting of a plugin.
type PluginField struct {
	About *string `json:"about"`

	Choices []string `json:"choices"`

	Kind Kind `json:"kind"`

	Label string `json:"label"`

	// The plugin does nothing before this is filled in.
	Must bool `json:"must"`

	Name string `json:"name"`
}

// What a plugin says about itself.
type PluginHead struct {
	About string `json:"about"`

	// The events it hears, with `message.*` for a group of them.
	Events []string `json:"events"`

	Fields []PluginField `json:"fields"`

	ID string `json:"id"`

	Name string `json:"name"`

	Version string `json:"version"`
}

type PluginLine struct {
	At int64 `json:"at"`

	Text string `json:"text"`
}

// Since the start of WavePost.
type PluginLog struct {
	// Events it never heard, because 200 others were already waiting for it.
	Dropped int64 `json:"dropped"`

	// The last 50 lines, the oldest first.
	Lines []PluginLine `json:"lines"`
}

// One of online, offline.
type Presence = string

// What a blast would do, without sending anything.
type Preview struct {
	// At most 100.
	Errors []RowError `json:"errors"`

	EstimatedSeconds int64 `json:"estimated_seconds"`

	// Left out because of `skip_blasts`.
	HadEarlier int64 `json:"had_earlier"`

	Invalid int64 `json:"invalid"`

	OptedOut int64 `json:"opted_out"`

	// The first three messages as the people would get them.
	Samples []Sample `json:"samples"`

	Total int64 `json:"total"`

	Valid int64 `json:"valid"`

	Variables []string `json:"variables"`
}

type Price struct {
	// In thousandths: 12500 is 12.5.
	Amount1000 int64 `json:"amount_1000"`

	Currency *string `json:"currency"`
}

// Nothing where WhatsApp did not name the setting.
type Privacy struct {
	// One of everyone, contacts, nobody, contacts_except, chosen_contacts, chosen_list, same_as_last_seen, known, off, on.
	About *string `json:"about"`

	// One of everyone, contacts, nobody, contacts_except, chosen_contacts, chosen_list, same_as_last_seen, known, off, on.
	Calls *string `json:"calls"`

	// One of everyone, contacts, nobody, contacts_except, chosen_contacts, chosen_list, same_as_last_seen, known, off, on.
	Defense *string `json:"defense"`

	// One of everyone, contacts, nobody, contacts_except, chosen_contacts, chosen_list, same_as_last_seen, known, off, on.
	GroupAdd *string `json:"group_add"`

	// One of everyone, contacts, nobody, contacts_except, chosen_contacts, chosen_list, same_as_last_seen, known, off, on.
	LastSeen *string `json:"last_seen"`

	// One of everyone, contacts, nobody, contacts_except, chosen_contacts, chosen_list, same_as_last_seen, known, off, on.
	Messages *string `json:"messages"`

	// One of everyone, contacts, nobody, contacts_except, chosen_contacts, chosen_list, same_as_last_seen, known, off, on.
	Online *string `json:"online"`

	// One of everyone, contacts, nobody, contacts_except, chosen_contacts, chosen_list, same_as_last_seen, known, off, on.
	Picture *string `json:"picture"`

	// One of everyone, contacts, nobody, contacts_except, chosen_contacts, chosen_list, same_as_last_seen, known, off, on.
	ReadReceipts *string `json:"read_receipts"`

	// Who sees the statuses this number posts from the phone. It can only be changed there. Nothing until the phone told it. One of everyone, contacts, nobody, contacts_except, chosen_contacts, chosen_list, same_as_last_seen, known, off, on.
	Status *string `json:"status"`

	// The people on the list behind `status`: those who see the statuses, or with `contacts_except` those who do not.
	StatusPeople []string `json:"status_people,omitempty"`

	// One of everyone, contacts, nobody, contacts_except, chosen_contacts, chosen_list, same_as_last_seen, known, off, on.
	Stickers *string `json:"stickers"`
}

// Choose whether the phone and all linked devices of this number make previews of links.
type PrivacyLinkPreviews struct {
	// `true` makes previews, `false` stops them.
	On bool `json:"on"`
}

// Set the timer that new chats begin with. 0 lets messages stay.
type PrivacyNewChats struct {
	// 0, 86400, 604800 or 7776000.
	Seconds int64 `json:"seconds"`
}

// One of everyone, contacts, nobody, contacts_except, chosen_contacts, chosen_list, same_as_last_seen, known, off, on.
type PrivacyValue = string

type Product struct {
	// The number the business itself uses.
	Code *string `json:"code"`

	Description *string `json:"description"`

	Hidden bool `json:"hidden"`

	ID string `json:"id"`

	InStock *bool `json:"in_stock"`

	Name *string `json:"name"`

	Pictures []string `json:"pictures"`

	Price *Price `json:"price"`

	// What WhatsApp decided about it: `approved`, `pending` or `rejected`. Nobody sees it before it is approved.
	Review *string `json:"review"`

	SalePrice *Price `json:"sale_price"`

	URL *string `json:"url"`
}

// Products of one catalog under one heading.
type ProductGroup struct {
	// The ids of the products, from `business.products`.
	Products []string `json:"products"`

	Title *string `json:"title,omitempty"`
}

// Products of one catalog under one heading.
type ProductGroupAnswer struct {
	// The ids of the products, from `business.products`.
	Products []string `json:"products"`

	Title string `json:"title"`
}

type Products struct {
	Next *string `json:"next"`

	Products []Product `json:"products"`
}

// Show this number as online or offline. While it is online, its phone stays silent for new messages.
type ProfilePresence struct {
	// Whether people see this number as online.
	Presence Presence `json:"presence"`
}

// Change the about text.
type ProfileSetAbout struct {
	// The line under the name. Empty takes it away.
	About *string `json:"about,omitempty"`
}

// Change the name other people see.
type ProfileSetName struct {
	// The name people see who have not saved this number.
	Name string `json:"name"`
}

// Set a short text status with an emoji that can end by itself.
type ProfileSetNote struct {
	// One emoji beside the note.
	Emoji *string `json:"emoji,omitempty"`

	// How long the note stays. Without it, until you remove it.
	EndsAfterSeconds *int64 `json:"ends_after_seconds,omitempty"`

	// The note people see at the picture of this number.
	Text string `json:"text"`
}

// Change the profile picture.
type ProfileSetPicture struct {
	Picture Media `json:"picture"`
}

type Progress struct {
	Chats int64 `json:"chats"`

	ChatsDone int64 `json:"chats_done"`

	ChatsFailed int64 `json:"chats_failed"`

	CurrentChat *string `json:"current_chat"`

	EndedAt *int64 `json:"ended_at"`

	Error *string `json:"error"`

	Messages int64 `json:"messages"`

	MessagesDone int64 `json:"messages_done"`

	MessagesFailed int64 `json:"messages_failed"`

	StartedAt *int64 `json:"started_at"`

	// `idle`, `running`, `completed` or `failed`.
	State string `json:"state"`
}

type ProxyInfo struct {
	// It goes without any proxy, whatever the shared list holds.
	Direct bool `json:"direct"`

	// The proxy it goes through: its own, or the one for the whole server.
	InUse *string `json:"in_use"`

	// The device's own proxy, without its name and password.
	Proxy *string `json:"proxy"`

	// Whether the device was connected and now connects again.
	Reconnected bool `json:"reconnected"`
}

// What a trial of a proxy found.
type ProxyTried struct {
	Error *string `json:"error"`

	// The address the proxy leaves from, and its country.
	Exit *Exit `json:"exit"`

	Reachable bool `json:"reachable"`

	// The HTTP status WhatsApp Web answered with.
	Status *int64 `json:"status"`

	TookMs int64 `json:"took_ms"`
}

type Purge struct {
	// Only tell which ones it would delete. Send `false` to delete them.
	DryRun *bool `json:"dry_run,omitempty"`

	// Numbers that sent and got nothing for so many days, and that are not connected now.
	UnusedDays int64 `json:"unused_days"`
}

type Purged struct {
	Devices []Unused `json:"devices"`

	// Nothing was deleted. This is only the list.
	DryRun bool `json:"dry_run"`
}

type Reaction struct {
	At int64 `json:"at"`

	Emoji string `json:"emoji"`

	Sender string `json:"sender"`
}

// One person and how far the message got with them.
type Reader struct {
	// Unix seconds. Empty when WhatsApp told only a later step.
	DeliveredAt *int64 `json:"delivered_at"`

	ID string `json:"id"`

	Name *string `json:"name,omitempty"`

	// Only for voice notes.
	PlayedAt *int64 `json:"played_at"`

	// Stays empty for people who switched their read receipts off.
	ReadAt *int64 `json:"read_at"`
}

type Readers struct {
	// How many people the message reached, those who read it included.
	Delivered int64 `json:"delivered"`

	// The newest first.
	People []Reader `json:"people"`

	Played int64 `json:"played"`

	// How many people read it. For a status these are its viewers.
	Read int64 `json:"read"`
}

// A stored file. Use its id as `{"id": ...}` wherever an operation takes a file.
type Ready struct {
	Animated *bool `json:"animated,omitempty"`

	Height *int64 `json:"height,omitempty"`

	ID string `json:"id"`

	Mime string `json:"mime"`

	// How many pages a document has.
	Pages *int64 `json:"pages,omitempty"`

	Seconds *int64 `json:"seconds,omitempty"`

	// SHA-256 of a received file, in base64.
	Sha256 *string `json:"sha256,omitempty"`

	Size int64 `json:"size"`

	// A small JPEG in base64.
	Thumbnail *string `json:"thumbnail,omitempty"`

	// 64 steps of loudness in base64.
	Waveform *string `json:"waveform,omitempty"`

	Width *int64 `json:"width,omitempty"`
}

type Recipient struct {
	Error *string `json:"error"`

	MessageID *string `json:"message_id"`

	N int64 `json:"n"`

	// When it went to WhatsApp.
	SentAt *int64 `json:"sent_at"`

	// `pending`, `sending`, `sent`, `delivered`, `read`, `failed`, `skipped` or `cancelled`.
	Status string `json:"status"`

	To string `json:"to"`

	Variables map[string]string `json:"variables"`
}

// The program that carries the messages of a device.
type Relay struct {
	Gateway *string `json:"gateway"`

	Name *string `json:"name"`

	Number string `json:"number"`

	// Only in the answer to `relay.connect`. Nothing shows it again.
	Secret *string `json:"secret,omitempty"`

	Since int64 `json:"since"`

	URL string `json:"url"`
}

// A message that somebody wrote to this device.
type RelayMessage struct {
	// When it was written, in unix seconds. Now when left out.
	At *int64 `json:"at,omitempty"`

	// What it says, in the form that messages have everywhere here, such as `{"type": "text", "text": "Hi"}`.
	Content Content `json:"content"`

	// Who wrote it: a phone number with country code.
	From Address `json:"from"`

	// The address of the group it was written in. Left out for a message to this device alone.
	Group *Address `json:"group,omitempty"`

	// Your own id of the message, up to 128 characters. The same id is taken once, so you can safely send it again.
	ID *string `json:"id,omitempty"`

	// The name of the person who wrote it.
	Name *string `json:"name,omitempty"`

	// The id of the message it answers.
	ReplyTo *string `json:"reply_to,omitempty"`
}

// One of delivered, read, failed, played.
type RelayState = string

// How far messages of this device got.
type RelayStatus struct {
	// When it happened, in unix seconds. Now when left out.
	At *int64 `json:"at,omitempty"`

	// Who got or read it. Needed for a message in a group.
	From *Address `json:"from,omitempty"`

	// The ids that WavePost gave with the messages, up to 100.
	Ids []string `json:"ids"`

	// Why a message failed, in a sentence.
	Reason *string `json:"reason,omitempty"`

	// What became of them.
	State RelayState `json:"state"`
}

// The id a message has here.
type RelayTaken struct {
	ID string `json:"id"`
}

// It has no `Debug`, so the secret cannot end up in a log.
type RelayWish struct {
	// Where your program reaches this gateway, such as `https://wavepost.example.com`. It stands in front of the links to files.
	Gateway *string `json:"gateway,omitempty"`

	// The name of the device as others see it.
	Name *string `json:"name,omitempty"`

	// The phone number that this device stands for, with country code.
	Number Address `json:"number"`

	// Signs every request in the header `X-Hub-Signature-256`, as webhooks are signed. WavePost makes one when you give none.
	Secret *string `json:"secret,omitempty"`

	// Where your program takes messages. Each one arrives as a POST with a JSON body.
	URL string `json:"url"`
}

type Release struct {
	// The page that says what is new in it.
	Page string `json:"page"`

	Version string `json:"version"`
}

// One of once, hourly, daily, weekly, monthly.
type Repeat = string

type Report struct {
	MessageID string `json:"message_id"`

	Reporters []string `json:"reporters"`
}

type RequestCode struct {
	// Whether the code comes by SMS or in a call.
	By CodeBy `json:"by"`

	// The language of the message or the voice, such as `id` or `en_US`.
	Language string `json:"language"`
}

type RequestMetrics struct {
	Answered int64 `json:"answered"`

	// Answers from 500 on.
	Failed int64 `json:"failed"`

	// Answers from 400 to 499, for a request with a fault or without permission.
	Refused int64 `json:"refused"`

	// Time spent on all of them together.
	Seconds float64 `json:"seconds"`
}

type Resent struct {
	Count int64 `json:"count"`
}

type Resynced struct {
	// The lists that are up to date now.
	Done []string `json:"done"`

	// The lists that could not be fetched. Try again later.
	Failed []string `json:"failed"`
}

type RowError struct {
	Error string `json:"error"`

	Phone string `json:"phone"`

	// The line in the CSV, or the place in `recipients` counted from 1.
	Row int64 `json:"row"`
}

// When a message arrives that fits, do this. Rules are tried in the order they were made.
type Rule struct {
	Chats Where `json:"chats"`

	// The same person sets this rule off once in this time. 60 when left out, so two robots cannot chat for ever.
	CooldownSeconds *int64 `json:"cooldown_seconds"`

	CreatedAt int64 `json:"created_at"`

	// Only the first message a person ever sends, for a welcome.
	FirstOnly bool `json:"first_only"`

	// Start this follow-up for the person. Nothing changes for somebody who is in the middle of it.
	FollowUp *string `json:"follow_up"`

	ForwardTo *Address `json:"forward_to"`

	// Only messages from these people.
	From []Address `json:"from"`

	// Try the rules after this one too.
	GoOn bool `json:"go_on"`

	Hits int64 `json:"hits"`

	Hours *HoursAnswer `json:"hours"`

	ID string `json:"id"`

	// Only messages of these kinds, such as `voice` or `image`. Every kind when left out.
	Kinds []string `json:"kinds"`

	// Put this label on the chat.
	Label *string `json:"label"`

	LastAt *int64 `json:"last_at"`

	MarkRead bool `json:"mark_read"`

	Match Match `json:"match"`

	// So many automatic answers one chat gets in an hour, and three times as many in a day. After that the rule is quiet there, because another robot is probably answering it. 20 when left out, 0 means no limit.
	MostAnswersPerHour *int64 `json:"most_answers_per_hour"`

	Name string `json:"name"`

	Paused bool `json:"paused"`

	// Quote the message in the reply.
	Quote bool `json:"quote"`

	React *string `json:"react"`

	// `{{name}}`, `{{phone}}` and `{{text}}` are filled in.
	Reply *ContentAnswer `json:"reply"`

	// Show "typing" for this long before the reply. At most 30.
	TypingSeconds int64 `json:"typing_seconds"`

	// Upper and lower case count as the same. Empty means every message.
	Words []string `json:"words"`
}

type Sample struct {
	Content ContentAnswer `json:"content"`

	To string `json:"to"`
}

type Say struct {
	// From 0.25 to 4. 1 is normal.
	Speed *float64 `json:"speed,omitempty"`

	// At most 4096 characters.
	Text string `json:"text"`

	// One of `speech.voices`. The one of the server's settings when left out.
	Voice *string `json:"voice,omitempty"`
}

type Scan struct {
	// The text to draw as a QR code.
	Code *string `json:"code"`

	ExpiresAt *int64 `json:"expires_at"`

	// True when the number is linked and there is nothing to scan.
	Linked bool `json:"linked"`

	// A picture of the code that needs no API key, until the code expires.
	Picture *string `json:"picture"`

	// The same picture as an SVG, sharp at every size.
	Svg *string `json:"svg"`
}

// What to send and when.
type Schedule struct {
	// A bot begins a conversation at that time, in place of a message.
	Bot *Begin `json:"bot,omitempty"`

	// What to send. Leave it out when a bot begins instead.
	Content *ContentAnswer `json:"content,omitempty"`

	CreatedAt int64 `json:"created_at"`

	// For a monthly repeat, 1 to 31. A shorter month uses its last day.
	DayOfMonth *int64 `json:"day_of_month"`

	// No more after this moment, in Unix seconds.
	EndsAt *int64 `json:"ends_at"`

	Extras Extras `json:"extras"`

	// The first time, in Unix seconds.
	FirstAt int64 `json:"first_at"`

	ID string `json:"id"`

	LastError *string `json:"last_error"`

	LastMessageID *string `json:"last_message_id"`

	LastRunAt *int64 `json:"last_run_at"`

	// Stop after this many messages.
	Most *int64 `json:"most"`

	// Your own name for it.
	Name *string `json:"name"`

	NextRunAt *int64 `json:"next_run_at"`

	Repeat Repeat `json:"repeat"`

	Runs int64 `json:"runs"`

	// `active`, `paused`, `completed`, `failed` or `cancelled`.
	Status string `json:"status"`

	// The clock the repeats follow, such as `Europe/London`. Summer time is taken into account. UTC when left out.
	Timezone *string `json:"timezone"`

	To Destination `json:"to"`

	// The person or group it writes to, when their name is known. Only in the list.
	ToName *string `json:"to_name,omitempty"`

	UpdatedAt int64 `json:"updated_at"`

	// For a weekly repeat: 0 or 7 is Sunday, 6 is Saturday. The day of `first_at` when left out.
	Weekdays []int64 `json:"weekdays"`
}

// What a key may do. A key holds any set of these. One of read, send, manage, privacy, delete, session, admin, files.
type Scope = string

// Whether somebody is online now.
type Seen struct {
	// Unix time in seconds. Empty when the person hides it.
	LastSeen *int64 `json:"last_seen"`

	// `online`, `offline`, or `unknown` when WhatsApp says nothing: the person hides it, or never wrote with this number.
	State string `json:"state"`
}

// What came out of a message this number sent to itself.
type SelfTest struct {
	At int64 `json:"at"`

	Error *string `json:"error"`

	Ok bool `json:"ok"`

	// The first connection gave no answer, so a new one was opened.
	Reconnected bool `json:"reconnected"`

	// Until WhatsApp answered.
	TookMs int64 `json:"took_ms"`
}

// Send several images and videos as one album.
type SendAlbum struct {
	// Send it at once, also outside the sending hours of this device. For a login code, for example.
	AnyHour *bool `json:"any_hour,omitempty"`

	// A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
	ByPerson *bool `json:"by_person,omitempty"`

	// The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	// Show the message as forwarded.
	Forwarded *bool `json:"forwarded,omitempty"`

	// Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
	Important *bool `json:"important,omitempty"`

	// 2 to 30 images or videos.
	Items []AlbumItem `json:"items"`

	// Mention everyone in the group without listing them.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention. Write `@` and their number in the text where the name should appear.
	Mentions []Address `json:"mentions,omitempty"`

	// Your own data about this message. It comes back with the message and in its webhooks.
	Metadata any `json:"metadata,omitempty"`

	// The id of the message this one answers.
	ReplyTo *string `json:"reply_to,omitempty"`

	// Unix time in seconds to send the message at. It is sent at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To Destination `json:"to"`

	// Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// A message of any kind. `type` says which one.
type SendAny struct {
	// Send it at once, also outside the sending hours of this device. For a login code, for example.
	AnyHour *bool `json:"any_hour,omitempty"`

	// A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
	ByPerson *bool `json:"by_person,omitempty"`

	// The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	// Show the message as forwarded.
	Forwarded *bool `json:"forwarded,omitempty"`

	// Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
	Important *bool `json:"important,omitempty"`

	// Show a preview of the first link in the text.
	LinkPreview *bool `json:"link_preview,omitempty"`

	// Mention everyone in the group without listing them.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention. Write `@` and their number in the text where the name should appear.
	Mentions []Address `json:"mentions,omitempty"`

	// Your own data about this message. It comes back with the message and in its webhooks.
	Metadata any `json:"metadata,omitempty"`

	// The id of the message this one answers.
	ReplyTo *string `json:"reply_to,omitempty"`

	// Unix time in seconds to send the message at. It is sent at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	Text *string `json:"text,omitempty"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To Destination `json:"to"`

	// One of text, link, image, video, gif, video_note, voice, audio, document, sticker, location, live_location, contacts, poll, quiz, event, list, buttons, carousel, product, products, catalog, order, bill, order_status, invoice, payment_request, scheduled_call, channel_invite, raw, group_invite, channel_admin_invite, album, phone_request, location_request, template, flow.
	Type string `json:"type"`

	// Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`

	Description *string `json:"description,omitempty"`

	Picture *Media `json:"picture,omitempty"`

	Title *string `json:"title,omitempty"`

	URL *string `json:"url,omitempty"`

	Caption *string `json:"caption,omitempty"`

	// Shrink it to 1280 pixels first, like the phone app does.
	Compress *bool `json:"compress,omitempty"`

	File *Media `json:"file,omitempty"`

	ViewOnce *bool `json:"view_once,omitempty"`

	Address *string `json:"address,omitempty"`

	Latitude *float64 `json:"latitude,omitempty"`

	Longitude *float64 `json:"longitude,omitempty"`

	Name *string `json:"name,omitempty"`

	AccuracyMeters *int64 `json:"accuracy_meters,omitempty"`

	// Direction in degrees from north.
	Heading *int64 `json:"heading,omitempty"`

	// Counts up with every update of the same live location.
	Sequence *int64 `json:"sequence,omitempty"`

	// Meters per second.
	Speed *float64 `json:"speed,omitempty"`

	Contacts []ContactCard `json:"contacts,omitempty"`

	// How many answers one person may pick. One when left out.
	Choices *int64 `json:"choices,omitempty"`

	EndsAt *int64 `json:"ends_at,omitempty"`

	// The people in the chat do not see who voted for what. You still do.
	HiddenVoters *bool `json:"hidden_voters,omitempty"`

	Options []string `json:"options,omitempty"`

	Question *string `json:"question,omitempty"`

	// The right answer, written exactly like in `options`.
	Correct *string `json:"correct,omitempty"`

	// Set when it was called off, which `messages.call_off` does.
	Canceled *bool `json:"canceled,omitempty"`

	// Let people bring guests.
	ExtraGuests *bool `json:"extra_guests,omitempty"`

	JoinLink *string `json:"join_link,omitempty"`

	Place *Place `json:"place,omitempty"`

	// Unix time in seconds.
	StartsAt *int64 `json:"starts_at,omitempty"`

	// The text on the button that opens the form.
	Button *string `json:"button,omitempty"`

	Footer *string `json:"footer,omitempty"`

	Sections any `json:"sections,omitempty"`

	Buttons []Button `json:"buttons,omitempty"`

	// 2 to 10 cards.
	Cards []Card `json:"cards,omitempty"`

	Currency *string `json:"currency,omitempty"`

	// The business that owns the catalog.
	Owner *Address `json:"owner,omitempty"`

	Price *float64 `json:"price,omitempty"`

	ProductID *string `json:"product_id,omitempty"`

	// Lower than the price, which is then shown crossed out.
	SalePrice *float64 `json:"sale_price,omitempty"`

	Items any `json:"items,omitempty"`

	// The id of the order.
	Order *string `json:"order,omitempty"`

	// The business that sells them.
	Seller *string `json:"seller,omitempty"`

	Token *string `json:"token,omitempty"`

	// The total times 1000.
	Total1000 *int64 `json:"total_1000,omitempty"`

	Bill *Bill `json:"bill,omitempty"`

	Note *string `json:"note,omitempty"`

	// The `reference` of the bill.
	Reference *string `json:"reference,omitempty"`

	Status *OrderStep `json:"status,omitempty"`

	Amount *float64 `json:"amount,omitempty"`

	ExpiresAt *int64 `json:"expires_at,omitempty"`

	Video *bool `json:"video,omitempty"`

	Channel *Address `json:"channel,omitempty"`

	// Such as `{"extendedTextMessage": {"text": "Hello"}}`. Bytes are base64. It goes out as it is, without mentions or an answer added.
	Message any `json:"message,omitempty"`

	// The code at the end of the invite link, or the one a group operation returned for this person.
	Code *string `json:"code,omitempty"`

	Group *Address `json:"group,omitempty"`

	// What fills the blanks, in Meta's own form: `[{"type": "body", "parameters": [{"type": "text", "text": "Ben"}]}]`.
	Components []any `json:"components,omitempty"`

	// The language of the template as Meta writes it, such as `id` or `en_US`.
	Language *string `json:"language,omitempty"`

	// What the first screen gets to show.
	Data any `json:"data,omitempty"`

	// Send a flow that is not published yet, to try it.
	Draft *bool `json:"draft,omitempty"`

	// The id of the flow, or its name.
	Flow *string `json:"flow,omitempty"`

	// The first screen. Without it, the endpoint of the flow is asked.
	Screen *string `json:"screen,omitempty"`
}

// Send an audio file.
type SendAudio struct {
	// Send it at once, also outside the sending hours of this device. For a login code, for example.
	AnyHour *bool `json:"any_hour,omitempty"`

	// A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
	ByPerson *bool `json:"by_person,omitempty"`

	// The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	File Media `json:"file"`

	// Show the message as forwarded.
	Forwarded *bool `json:"forwarded,omitempty"`

	// Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
	Important *bool `json:"important,omitempty"`

	// Mention everyone in the group without listing them.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention. Write `@` and their number in the text where the name should appear.
	Mentions []Address `json:"mentions,omitempty"`

	// Your own data about this message. It comes back with the message and in its webhooks.
	Metadata any `json:"metadata,omitempty"`

	// The id of the message this one answers.
	ReplyTo *string `json:"reply_to,omitempty"`

	// Unix time in seconds to send the message at. It is sent at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To Destination `json:"to"`

	// Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// Send a bill with its products, the total, and how to pay it.
type SendBill struct {
	// Send it at once, also outside the sending hours of this device. For a login code, for example.
	AnyHour *bool `json:"any_hour,omitempty"`

	// What is bought, what it costs and how it can be paid.
	Bill Bill `json:"bill"`

	// A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
	ByPerson *bool `json:"by_person,omitempty"`

	// The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	// An image above it.
	File *Media `json:"file,omitempty"`

	// A small grey line at the end.
	Footer *string `json:"footer,omitempty"`

	// Show the message as forwarded.
	Forwarded *bool `json:"forwarded,omitempty"`

	// Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
	Important *bool `json:"important,omitempty"`

	// Mention everyone in the group without listing them.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention. Write `@` and their number in the text where the name should appear.
	Mentions []Address `json:"mentions,omitempty"`

	// Your own data about this message. It comes back with the message and in its webhooks.
	Metadata any `json:"metadata,omitempty"`

	// The id of the message this one answers.
	ReplyTo *string `json:"reply_to,omitempty"`

	// Unix time in seconds to send the message at. It is sent at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// The words above the buttons, the cards or the list.
	Text string `json:"text"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To Destination `json:"to"`

	// Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// Send a text with buttons, and an image or video above it if you like.
type SendButtons struct {
	// Send it at once, also outside the sending hours of this device. For a login code, for example.
	AnyHour *bool `json:"any_hour,omitempty"`

	// 1 to 10 buttons: a reply, a link, a call or a code to copy.
	Buttons []Button `json:"buttons"`

	// A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
	ByPerson *bool `json:"by_person,omitempty"`

	// The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	File *Media `json:"file,omitempty"`

	// A small grey line at the end.
	Footer *string `json:"footer,omitempty"`

	// Show the message as forwarded.
	Forwarded *bool `json:"forwarded,omitempty"`

	// Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
	Important *bool `json:"important,omitempty"`

	// Mention everyone in the group without listing them.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention. Write `@` and their number in the text where the name should appear.
	Mentions []Address `json:"mentions,omitempty"`

	// Your own data about this message. It comes back with the message and in its webhooks.
	Metadata any `json:"metadata,omitempty"`

	// The id of the message this one answers.
	ReplyTo *string `json:"reply_to,omitempty"`

	// Unix time in seconds to send the message at. It is sent at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// The words above the buttons, the cards or the list.
	Text string `json:"text"`

	// A bold line above the text.
	Title *string `json:"title,omitempty"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To Destination `json:"to"`

	// Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// Send cards that people swipe through.
type SendCarousel struct {
	// Send it at once, also outside the sending hours of this device. For a login code, for example.
	AnyHour *bool `json:"any_hour,omitempty"`

	// A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
	ByPerson *bool `json:"by_person,omitempty"`

	// 2 to 10 cards.
	Cards []Card `json:"cards"`

	// The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	// A small grey line at the end.
	Footer *string `json:"footer,omitempty"`

	// Show the message as forwarded.
	Forwarded *bool `json:"forwarded,omitempty"`

	// Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
	Important *bool `json:"important,omitempty"`

	// Mention everyone in the group without listing them.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention. Write `@` and their number in the text where the name should appear.
	Mentions []Address `json:"mentions,omitempty"`

	// Your own data about this message. It comes back with the message and in its webhooks.
	Metadata any `json:"metadata,omitempty"`

	// The id of the message this one answers.
	ReplyTo *string `json:"reply_to,omitempty"`

	// Unix time in seconds to send the message at. It is sent at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// The words above the buttons, the cards or the list.
	Text string `json:"text"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To Destination `json:"to"`

	// Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// Send the whole catalog of a business.
type SendCatalog struct {
	// Send it at once, also outside the sending hours of this device. For a login code, for example.
	AnyHour *bool `json:"any_hour,omitempty"`

	// A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
	ByPerson *bool `json:"by_person,omitempty"`

	// The line under the name of the catalog.
	Description *string `json:"description,omitempty"`

	// The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	File *Media `json:"file,omitempty"`

	// A small grey line at the end.
	Footer *string `json:"footer,omitempty"`

	// Show the message as forwarded.
	Forwarded *bool `json:"forwarded,omitempty"`

	// Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
	Important *bool `json:"important,omitempty"`

	// Mention everyone in the group without listing them.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention. Write `@` and their number in the text where the name should appear.
	Mentions []Address `json:"mentions,omitempty"`

	// Your own data about this message. It comes back with the message and in its webhooks.
	Metadata any `json:"metadata,omitempty"`

	// The business that owns the catalog.
	Owner Address `json:"owner"`

	// The id of the message this one answers.
	ReplyTo *string `json:"reply_to,omitempty"`

	// Unix time in seconds to send the message at. It is sent at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// The words above the buttons, the cards or the list.
	Text *string `json:"text,omitempty"`

	// A bold line above the text.
	Title string `json:"title"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To Destination `json:"to"`

	// Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// Send somebody the invitation to run a channel with you, made by `channels.invite_admin`.
type SendChannelAdminInvite struct {
	// Send it at once, also outside the sending hours of this device. For a login code, for example.
	AnyHour *bool `json:"any_hour,omitempty"`

	// A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
	ByPerson *bool `json:"by_person,omitempty"`

	// The words under the invitation.
	Caption *string `json:"caption,omitempty"`

	Channel Address `json:"channel"`

	// The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	// When the invitation ends, in Unix seconds.
	ExpiresAt *int64 `json:"expires_at,omitempty"`

	// Show the message as forwarded.
	Forwarded *bool `json:"forwarded,omitempty"`

	// Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
	Important *bool `json:"important,omitempty"`

	// Mention everyone in the group without listing them.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention. Write `@` and their number in the text where the name should appear.
	Mentions []Address `json:"mentions,omitempty"`

	// Your own data about this message. It comes back with the message and in its webhooks.
	Metadata any `json:"metadata,omitempty"`

	// The name of the channel, shown on the invitation.
	Name string `json:"name"`

	// The id of the message this one answers.
	ReplyTo *string `json:"reply_to,omitempty"`

	// Unix time in seconds to send the message at. It is sent at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To Destination `json:"to"`

	// Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// Send a card that invites people to follow a channel.
type SendChannelInvite struct {
	// Send it at once, also outside the sending hours of this device. For a login code, for example.
	AnyHour *bool `json:"any_hour,omitempty"`

	// A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
	ByPerson *bool `json:"by_person,omitempty"`

	// The words under the file. The marks for bold and italic work here too.
	Caption *string `json:"caption,omitempty"`

	Channel Address `json:"channel"`

	// The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	// Show the message as forwarded.
	Forwarded *bool `json:"forwarded,omitempty"`

	// Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
	Important *bool `json:"important,omitempty"`

	// Mention everyone in the group without listing them.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention. Write `@` and their number in the text where the name should appear.
	Mentions []Address `json:"mentions,omitempty"`

	// Your own data about this message. It comes back with the message and in its webhooks.
	Metadata any `json:"metadata,omitempty"`

	// The name of the channel, as the invitation shows it.
	Name string `json:"name"`

	// The picture on the card.
	Picture *Media `json:"picture,omitempty"`

	// The id of the message this one answers.
	ReplyTo *string `json:"reply_to,omitempty"`

	// Unix time in seconds to send the message at. It is sent at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To Destination `json:"to"`

	// Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// Send one or more contacts.
type SendContacts struct {
	// Send it at once, also outside the sending hours of this device. For a login code, for example.
	AnyHour *bool `json:"any_hour,omitempty"`

	// A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
	ByPerson *bool `json:"by_person,omitempty"`

	// 1 to 100 people whose cards you send.
	Contacts []ContactCard `json:"contacts"`

	// The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	// Show the message as forwarded.
	Forwarded *bool `json:"forwarded,omitempty"`

	// Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
	Important *bool `json:"important,omitempty"`

	// Mention everyone in the group without listing them.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention. Write `@` and their number in the text where the name should appear.
	Mentions []Address `json:"mentions,omitempty"`

	// Your own data about this message. It comes back with the message and in its webhooks.
	Metadata any `json:"metadata,omitempty"`

	// The id of the message this one answers.
	ReplyTo *string `json:"reply_to,omitempty"`

	// Unix time in seconds to send the message at. It is sent at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To Destination `json:"to"`

	// Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// Send any file as a document.
type SendDocument struct {
	// Send it at once, also outside the sending hours of this device. For a login code, for example.
	AnyHour *bool `json:"any_hour,omitempty"`

	// A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
	ByPerson *bool `json:"by_person,omitempty"`

	// The words under the file. The marks for bold and italic work here too.
	Caption *string `json:"caption,omitempty"`

	// The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	File Media `json:"file"`

	// Show the message as forwarded.
	Forwarded *bool `json:"forwarded,omitempty"`

	// Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
	Important *bool `json:"important,omitempty"`

	// Mention everyone in the group without listing them.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention. Write `@` and their number in the text where the name should appear.
	Mentions []Address `json:"mentions,omitempty"`

	// Your own data about this message. It comes back with the message and in its webhooks.
	Metadata any `json:"metadata,omitempty"`

	// The id of the message this one answers.
	ReplyTo *string `json:"reply_to,omitempty"`

	// Unix time in seconds to send the message at. It is sent at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To Destination `json:"to"`

	// Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// Send an event that people can answer.
type SendEvent struct {
	// Send it at once, also outside the sending hours of this device. For a login code, for example.
	AnyHour *bool `json:"any_hour,omitempty"`

	// A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
	ByPerson *bool `json:"by_person,omitempty"`

	// Set when it was called off, which `messages.call_off` does.
	Canceled *bool `json:"canceled,omitempty"`

	// More about the event.
	Description *string `json:"description,omitempty"`

	// The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	// When the event ends, in Unix seconds.
	EndsAt *int64 `json:"ends_at,omitempty"`

	// Let people bring guests.
	ExtraGuests *bool `json:"extra_guests,omitempty"`

	// Show the message as forwarded.
	Forwarded *bool `json:"forwarded,omitempty"`

	// Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
	Important *bool `json:"important,omitempty"`

	// Where people join. A link of `calls.link` opens a WhatsApp call.
	JoinLink *string `json:"join_link,omitempty"`

	// Mention everyone in the group without listing them.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention. Write `@` and their number in the text where the name should appear.
	Mentions []Address `json:"mentions,omitempty"`

	// Your own data about this message. It comes back with the message and in its webhooks.
	Metadata any `json:"metadata,omitempty"`

	// What the event is called.
	Name string `json:"name"`

	// Where it is.
	Place *Place `json:"place,omitempty"`

	// The id of the message this one answers.
	ReplyTo *string `json:"reply_to,omitempty"`

	// Unix time in seconds to send the message at. It is sent at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// Unix time in seconds.
	StartsAt int64 `json:"starts_at"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To Destination `json:"to"`

	// Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// Send a form of several screens (a WhatsApp Flow) with a button that opens it. Only a number on the official API can.
type SendFlow struct {
	// Send it at once, also outside the sending hours of this device. For a login code, for example.
	AnyHour *bool `json:"any_hour,omitempty"`

	// The text on the button that opens the form.
	Button string `json:"button"`

	// A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
	ByPerson *bool `json:"by_person,omitempty"`

	// What the first screen gets to show.
	Data any `json:"data,omitempty"`

	// The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	// Send a flow that is not published yet, to try it.
	Draft *bool `json:"draft,omitempty"`

	// The id of the flow, or its name.
	Flow string `json:"flow"`

	// A small grey line at the end.
	Footer *string `json:"footer,omitempty"`

	// Show the message as forwarded.
	Forwarded *bool `json:"forwarded,omitempty"`

	// Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
	Important *bool `json:"important,omitempty"`

	// Mention everyone in the group without listing them.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention. Write `@` and their number in the text where the name should appear.
	Mentions []Address `json:"mentions,omitempty"`

	// Your own data about this message. It comes back with the message and in its webhooks.
	Metadata any `json:"metadata,omitempty"`

	// The id of the message this one answers.
	ReplyTo *string `json:"reply_to,omitempty"`

	// The first screen. Without it, the endpoint of the flow is asked.
	Screen *string `json:"screen,omitempty"`

	// Unix time in seconds to send the message at. It is sent at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// The words above the buttons, the cards or the list.
	Text string `json:"text"`

	// A bold line above the text.
	Title *string `json:"title,omitempty"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To Destination `json:"to"`

	// Your own word for this one form. It comes back with the answers.
	Token *string `json:"token,omitempty"`

	// Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// Send a short clip that plays in a loop without sound. GIF files are converted.
type SendGif struct {
	// Send it at once, also outside the sending hours of this device. For a login code, for example.
	AnyHour *bool `json:"any_hour,omitempty"`

	// A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
	ByPerson *bool `json:"by_person,omitempty"`

	// The words under the file. The marks for bold and italic work here too.
	Caption *string `json:"caption,omitempty"`

	// The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	File Media `json:"file"`

	// Show the message as forwarded.
	Forwarded *bool `json:"forwarded,omitempty"`

	// Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
	Important *bool `json:"important,omitempty"`

	// Mention everyone in the group without listing them.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention. Write `@` and their number in the text where the name should appear.
	Mentions []Address `json:"mentions,omitempty"`

	// Your own data about this message. It comes back with the message and in its webhooks.
	Metadata any `json:"metadata,omitempty"`

	// The id of the message this one answers.
	ReplyTo *string `json:"reply_to,omitempty"`

	// Unix time in seconds to send the message at. It is sent at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To Destination `json:"to"`

	// Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// Send a private invitation to a group.
type SendGroupInvite struct {
	// Send it at once, also outside the sending hours of this device. For a login code, for example.
	AnyHour *bool `json:"any_hour,omitempty"`

	// A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
	ByPerson *bool `json:"by_person,omitempty"`

	// The words under the invitation.
	Caption *string `json:"caption,omitempty"`

	// The code at the end of the invite link, or the one a group operation returned for this person.
	Code string `json:"code"`

	// The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	// When the invitation ends, in Unix seconds.
	ExpiresAt *int64 `json:"expires_at,omitempty"`

	// Show the message as forwarded.
	Forwarded *bool `json:"forwarded,omitempty"`

	Group Address `json:"group"`

	// Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
	Important *bool `json:"important,omitempty"`

	// Mention everyone in the group without listing them.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention. Write `@` and their number in the text where the name should appear.
	Mentions []Address `json:"mentions,omitempty"`

	// Your own data about this message. It comes back with the message and in its webhooks.
	Metadata any `json:"metadata,omitempty"`

	// The name of the group, shown on the invitation.
	Name string `json:"name"`

	// The id of the message this one answers.
	ReplyTo *string `json:"reply_to,omitempty"`

	// Unix time in seconds to send the message at. It is sent at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To Destination `json:"to"`

	// Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// Send an image.
type SendImage struct {
	// Send it at once, also outside the sending hours of this device. For a login code, for example.
	AnyHour *bool `json:"any_hour,omitempty"`

	// A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
	ByPerson *bool `json:"by_person,omitempty"`

	// The words under the file. The marks for bold and italic work here too.
	Caption *string `json:"caption,omitempty"`

	// Shrink it to 1600 pixels first, like the phone app does.
	Compress *bool `json:"compress,omitempty"`

	// The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	File Media `json:"file"`

	// Show the message as forwarded.
	Forwarded *bool `json:"forwarded,omitempty"`

	// Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
	Important *bool `json:"important,omitempty"`

	// Mention everyone in the group without listing them.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention. Write `@` and their number in the text where the name should appear.
	Mentions []Address `json:"mentions,omitempty"`

	// Your own data about this message. It comes back with the message and in its webhooks.
	Metadata any `json:"metadata,omitempty"`

	// The id of the message this one answers.
	ReplyTo *string `json:"reply_to,omitempty"`

	// Unix time in seconds to send the message at. It is sent at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To Destination `json:"to"`

	// Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// It opens once and is gone.
	ViewOnce *bool `json:"view_once,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// Send an invoice: an image or a PDF with a note, which phones show as a payment.
type SendInvoice struct {
	// Send it at once, also outside the sending hours of this device. For a login code, for example.
	AnyHour *bool `json:"any_hour,omitempty"`

	// A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
	ByPerson *bool `json:"by_person,omitempty"`

	// The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	File Media `json:"file"`

	// Show the message as forwarded.
	Forwarded *bool `json:"forwarded,omitempty"`

	// Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
	Important *bool `json:"important,omitempty"`

	// Mention everyone in the group without listing them.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention. Write `@` and their number in the text where the name should appear.
	Mentions []Address `json:"mentions,omitempty"`

	// Your own data about this message. It comes back with the message and in its webhooks.
	Metadata any `json:"metadata,omitempty"`

	// A line that goes with it.
	Note *string `json:"note,omitempty"`

	// The id of the message this one answers.
	ReplyTo *string `json:"reply_to,omitempty"`

	// Unix time in seconds to send the message at. It is sent at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To Destination `json:"to"`

	// Your own number of the invoice.
	Token *string `json:"token,omitempty"`

	// Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// Send a link with a preview. What you leave out is read from the page.
type SendLink struct {
	// Send it at once, also outside the sending hours of this device. For a login code, for example.
	AnyHour *bool `json:"any_hour,omitempty"`

	// A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
	ByPerson *bool `json:"by_person,omitempty"`

	// The line under the title of the preview.
	Description *string `json:"description,omitempty"`

	// The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	// Show the message as forwarded.
	Forwarded *bool `json:"forwarded,omitempty"`

	// Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
	Important *bool `json:"important,omitempty"`

	// Mention everyone in the group without listing them.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention. Write `@` and their number in the text where the name should appear.
	Mentions []Address `json:"mentions,omitempty"`

	// Your own data about this message. It comes back with the message and in its webhooks.
	Metadata any `json:"metadata,omitempty"`

	Picture *Media `json:"picture,omitempty"`

	// The id of the message this one answers.
	ReplyTo *string `json:"reply_to,omitempty"`

	// Unix time in seconds to send the message at. It is sent at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// Text above the link.
	Text *string `json:"text,omitempty"`

	// The title of the preview. Without it the page is asked for one.
	Title *string `json:"title,omitempty"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To Destination `json:"to"`

	// Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// The address, with `https://`.
	URL string `json:"url"`

	// Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// Send a list that opens with a button.
type SendList struct {
	// Send it at once, also outside the sending hours of this device. For a login code, for example.
	AnyHour *bool `json:"any_hour,omitempty"`

	// The text on the button that opens the list.
	Button string `json:"button"`

	// A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
	ByPerson *bool `json:"by_person,omitempty"`

	// The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	// A small grey line at the end.
	Footer *string `json:"footer,omitempty"`

	// Show the message as forwarded.
	Forwarded *bool `json:"forwarded,omitempty"`

	// Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
	Important *bool `json:"important,omitempty"`

	// Mention everyone in the group without listing them.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention. Write `@` and their number in the text where the name should appear.
	Mentions []Address `json:"mentions,omitempty"`

	// Your own data about this message. It comes back with the message and in its webhooks.
	Metadata any `json:"metadata,omitempty"`

	// The id of the message this one answers.
	ReplyTo *string `json:"reply_to,omitempty"`

	// 1 to 10 parts of the list, with 10 rows in all.
	Sections []ListSection `json:"sections"`

	// Unix time in seconds to send the message at. It is sent at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// The words above the buttons, the cards or the list.
	Text string `json:"text"`

	// A bold line above the text.
	Title *string `json:"title,omitempty"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To Destination `json:"to"`

	// Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// Send a live location.
type SendLiveLocation struct {
	// How exact the place is.
	AccuracyMeters *int64 `json:"accuracy_meters,omitempty"`

	// Send it at once, also outside the sending hours of this device. For a login code, for example.
	AnyHour *bool `json:"any_hour,omitempty"`

	// A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
	ByPerson *bool `json:"by_person,omitempty"`

	// The words under the map.
	Caption *string `json:"caption,omitempty"`

	// The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	// Show the message as forwarded.
	Forwarded *bool `json:"forwarded,omitempty"`

	// Direction in degrees from north.
	Heading *int64 `json:"heading,omitempty"`

	// Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
	Important *bool `json:"important,omitempty"`

	// Degrees north, below zero for south.
	Latitude float64 `json:"latitude"`

	// Degrees east, below zero for west.
	Longitude float64 `json:"longitude"`

	// Mention everyone in the group without listing them.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention. Write `@` and their number in the text where the name should appear.
	Mentions []Address `json:"mentions,omitempty"`

	// Your own data about this message. It comes back with the message and in its webhooks.
	Metadata any `json:"metadata,omitempty"`

	// Shown on the message in place of the map.
	Picture *Media `json:"picture,omitempty"`

	// The id of the message this one answers.
	ReplyTo *string `json:"reply_to,omitempty"`

	// Unix time in seconds to send the message at. It is sent at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// Counts up with every update of the same live location.
	Sequence *int64 `json:"sequence,omitempty"`

	// Meters per second.
	Speed *float64 `json:"speed,omitempty"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To Destination `json:"to"`

	// Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// Send a place on the map.
type SendLocation struct {
	// The street and town, shown under the name of the place.
	Address *string `json:"address,omitempty"`

	// Send it at once, also outside the sending hours of this device. For a login code, for example.
	AnyHour *bool `json:"any_hour,omitempty"`

	// A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
	ByPerson *bool `json:"by_person,omitempty"`

	// The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	// Show the message as forwarded.
	Forwarded *bool `json:"forwarded,omitempty"`

	// Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
	Important *bool `json:"important,omitempty"`

	// Degrees north, below zero for south.
	Latitude float64 `json:"latitude"`

	// Degrees east, below zero for west.
	Longitude float64 `json:"longitude"`

	// Mention everyone in the group without listing them.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention. Write `@` and their number in the text where the name should appear.
	Mentions []Address `json:"mentions,omitempty"`

	// Your own data about this message. It comes back with the message and in its webhooks.
	Metadata any `json:"metadata,omitempty"`

	// The name of the place, shown above its address.
	Name *string `json:"name,omitempty"`

	// Shown on the message in place of the map.
	Picture *Media `json:"picture,omitempty"`

	// The id of the message this one answers.
	ReplyTo *string `json:"reply_to,omitempty"`

	// Unix time in seconds to send the message at. It is sent at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To Destination `json:"to"`

	// Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// A page about the place.
	URL *string `json:"url,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// Ask where somebody is, with a button that sends their location.
type SendLocationRequest struct {
	// Send it at once, also outside the sending hours of this device. For a login code, for example.
	AnyHour *bool `json:"any_hour,omitempty"`

	// A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
	ByPerson *bool `json:"by_person,omitempty"`

	// The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	// A small grey line at the end.
	Footer *string `json:"footer,omitempty"`

	// Show the message as forwarded.
	Forwarded *bool `json:"forwarded,omitempty"`

	// Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
	Important *bool `json:"important,omitempty"`

	// Mention everyone in the group without listing them.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention. Write `@` and their number in the text where the name should appear.
	Mentions []Address `json:"mentions,omitempty"`

	// Your own data about this message. It comes back with the message and in its webhooks.
	Metadata any `json:"metadata,omitempty"`

	// The id of the message this one answers.
	ReplyTo *string `json:"reply_to,omitempty"`

	// Unix time in seconds to send the message at. It is sent at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// The words above the button that shares a place.
	Text string `json:"text"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To Destination `json:"to"`

	// Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// Send an order that was put together in a catalog. `business.order` reads its products with `order` and `token`.
type SendOrder struct {
	// Send it at once, also outside the sending hours of this device. For a login code, for example.
	AnyHour *bool `json:"any_hour,omitempty"`

	// A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
	ByPerson *bool `json:"by_person,omitempty"`

	// Three letters, such as `USD` or `EUR`.
	Currency *string `json:"currency,omitempty"`

	// The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	// Show the message as forwarded.
	Forwarded *bool `json:"forwarded,omitempty"`

	// Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
	Important *bool `json:"important,omitempty"`

	// How many products.
	Items *int64 `json:"items,omitempty"`

	// Mention everyone in the group without listing them.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention. Write `@` and their number in the text where the name should appear.
	Mentions []Address `json:"mentions,omitempty"`

	// Your own data about this message. It comes back with the message and in its webhooks.
	Metadata any `json:"metadata,omitempty"`

	// The id of the order.
	Order string `json:"order"`

	// The id of the message this one answers.
	ReplyTo *string `json:"reply_to,omitempty"`

	// The business that sells them.
	Seller *string `json:"seller,omitempty"`

	// Unix time in seconds to send the message at. It is sent at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// The words above the buttons, the cards or the list.
	Text *string `json:"text,omitempty"`

	// A bold line above the text.
	Title *string `json:"title,omitempty"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To Destination `json:"to"`

	// Opens the order. WhatsApp makes it together with the id.
	Token string `json:"token"`

	// The total times 1000.
	Total1000 *int64 `json:"total_1000,omitempty"`

	// Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// Tell how far an order is that you sent a bill for.
type SendOrderStatus struct {
	// Send it at once, also outside the sending hours of this device. For a login code, for example.
	AnyHour *bool `json:"any_hour,omitempty"`

	// A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
	ByPerson *bool `json:"by_person,omitempty"`

	// The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	// A small grey line at the end.
	Footer *string `json:"footer,omitempty"`

	// Show the message as forwarded.
	Forwarded *bool `json:"forwarded,omitempty"`

	// Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
	Important *bool `json:"important,omitempty"`

	// Mention everyone in the group without listing them.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention. Write `@` and their number in the text where the name should appear.
	Mentions []Address `json:"mentions,omitempty"`

	// Your own data about this message. It comes back with the message and in its webhooks.
	Metadata any `json:"metadata,omitempty"`

	// Why, such as the reason it was cancelled.
	Note *string `json:"note,omitempty"`

	// The `reference` of the bill.
	Reference string `json:"reference"`

	// The id of the message this one answers.
	ReplyTo *string `json:"reply_to,omitempty"`

	// Unix time in seconds to send the message at. It is sent at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	Status OrderStep `json:"status"`

	// The words above the buttons, the cards or the list.
	Text string `json:"text"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To Destination `json:"to"`

	// Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// Ask for money with WhatsApp's own payment request, in countries where WhatsApp can pay.
type SendPaymentRequest struct {
	// How much, in the currency, such as `125000` or `9.95`.
	Amount float64 `json:"amount"`

	// Send it at once, also outside the sending hours of this device. For a login code, for example.
	AnyHour *bool `json:"any_hour,omitempty"`

	// A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
	ByPerson *bool `json:"by_person,omitempty"`

	// Three letters, such as `INR`.
	Currency string `json:"currency"`

	// The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	// Unix time in seconds.
	ExpiresAt *int64 `json:"expires_at,omitempty"`

	// Show the message as forwarded.
	Forwarded *bool `json:"forwarded,omitempty"`

	// Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
	Important *bool `json:"important,omitempty"`

	// Mention everyone in the group without listing them.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention. Write `@` and their number in the text where the name should appear.
	Mentions []Address `json:"mentions,omitempty"`

	// Your own data about this message. It comes back with the message and in its webhooks.
	Metadata any `json:"metadata,omitempty"`

	// A line that goes with it.
	Note *string `json:"note,omitempty"`

	// The id of the message this one answers.
	ReplyTo *string `json:"reply_to,omitempty"`

	// Unix time in seconds to send the message at. It is sent at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To Destination `json:"to"`

	// Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// Ask a person who hides their number to share it.
type SendPhoneRequest struct {
	// Send it at once, also outside the sending hours of this device. For a login code, for example.
	AnyHour *bool `json:"any_hour,omitempty"`

	// A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
	ByPerson *bool `json:"by_person,omitempty"`

	// The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	// Show the message as forwarded.
	Forwarded *bool `json:"forwarded,omitempty"`

	// Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
	Important *bool `json:"important,omitempty"`

	// Mention everyone in the group without listing them.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention. Write `@` and their number in the text where the name should appear.
	Mentions []Address `json:"mentions,omitempty"`

	// Your own data about this message. It comes back with the message and in its webhooks.
	Metadata any `json:"metadata,omitempty"`

	// The id of the message this one answers.
	ReplyTo *string `json:"reply_to,omitempty"`

	// Unix time in seconds to send the message at. It is sent at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To Destination `json:"to"`

	// Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// Send a poll.
type SendPoll struct {
	// Send it at once, also outside the sending hours of this device. For a login code, for example.
	AnyHour *bool `json:"any_hour,omitempty"`

	// A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
	ByPerson *bool `json:"by_person,omitempty"`

	// How many answers one person may pick. One when left out.
	Choices *int64 `json:"choices,omitempty"`

	// The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	// When the voting ends, in seconds since 1970. A vote after it does not count.
	EndsAt *int64 `json:"ends_at,omitempty"`

	// Show the message as forwarded.
	Forwarded *bool `json:"forwarded,omitempty"`

	// The people in the chat do not see who voted for what. You still do.
	HiddenVoters *bool `json:"hidden_voters,omitempty"`

	// Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
	Important *bool `json:"important,omitempty"`

	// Mention everyone in the group without listing them.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention. Write `@` and their number in the text where the name should appear.
	Mentions []Address `json:"mentions,omitempty"`

	// Your own data about this message. It comes back with the message and in its webhooks.
	Metadata any `json:"metadata,omitempty"`

	// 2 to 12 answers.
	Options []string `json:"options"`

	// What you ask.
	Question string `json:"question"`

	// The id of the message this one answers.
	ReplyTo *string `json:"reply_to,omitempty"`

	// Unix time in seconds to send the message at. It is sent at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To Destination `json:"to"`

	// Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// Send a product of a WhatsApp catalog.
type SendProduct struct {
	// Send it at once, also outside the sending hours of this device. For a login code, for example.
	AnyHour *bool `json:"any_hour,omitempty"`

	// A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
	ByPerson *bool `json:"by_person,omitempty"`

	// Three letters, such as `USD`.
	Currency *string `json:"currency,omitempty"`

	// The words under the name of the product.
	Description *string `json:"description,omitempty"`

	// The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	File *Media `json:"file,omitempty"`

	// A small grey line at the end.
	Footer *string `json:"footer,omitempty"`

	// Show the message as forwarded.
	Forwarded *bool `json:"forwarded,omitempty"`

	// Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
	Important *bool `json:"important,omitempty"`

	// Mention everyone in the group without listing them.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention. Write `@` and their number in the text where the name should appear.
	Mentions []Address `json:"mentions,omitempty"`

	// Your own data about this message. It comes back with the message and in its webhooks.
	Metadata any `json:"metadata,omitempty"`

	// The business that owns the catalog.
	Owner Address `json:"owner"`

	// The price in the currency, such as `125000` or `9.95`.
	Price *float64 `json:"price,omitempty"`

	// The id of the product in your catalog.
	ProductID string `json:"product_id"`

	// The id of the message this one answers.
	ReplyTo *string `json:"reply_to,omitempty"`

	// Lower than the price, which is then shown crossed out.
	SalePrice *float64 `json:"sale_price,omitempty"`

	// Unix time in seconds to send the message at. It is sent at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// The words under the product.
	Text *string `json:"text,omitempty"`

	// The name of the product.
	Title string `json:"title"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To Destination `json:"to"`

	// Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// A page about the product.
	URL *string `json:"url,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// Send several products of a WhatsApp catalog in one message.
type SendProducts struct {
	// Send it at once, also outside the sending hours of this device. For a login code, for example.
	AnyHour *bool `json:"any_hour,omitempty"`

	// The text on the button that opens the list.
	Button string `json:"button"`

	// A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
	ByPerson *bool `json:"by_person,omitempty"`

	// The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	// A small grey line at the end.
	Footer *string `json:"footer,omitempty"`

	// Show the message as forwarded.
	Forwarded *bool `json:"forwarded,omitempty"`

	// Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
	Important *bool `json:"important,omitempty"`

	// Mention everyone in the group without listing them.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention. Write `@` and their number in the text where the name should appear.
	Mentions []Address `json:"mentions,omitempty"`

	// Your own data about this message. It comes back with the message and in its webhooks.
	Metadata any `json:"metadata,omitempty"`

	// The business that owns the catalog.
	Owner Address `json:"owner"`

	// The id of the message this one answers.
	ReplyTo *string `json:"reply_to,omitempty"`

	// At most 30 products in all. The picture of the first one is on the message.
	Sections []ProductGroup `json:"sections"`

	// Unix time in seconds to send the message at. It is sent at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// The words above the buttons, the cards or the list.
	Text string `json:"text"`

	// A bold line above the text.
	Title *string `json:"title,omitempty"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To Destination `json:"to"`

	// Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// Send a quiz: a poll with one right answer.
type SendQuiz struct {
	// Send it at once, also outside the sending hours of this device. For a login code, for example.
	AnyHour *bool `json:"any_hour,omitempty"`

	// A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
	ByPerson *bool `json:"by_person,omitempty"`

	// The right answer, written exactly like in `options`.
	Correct string `json:"correct"`

	// The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	// Show the message as forwarded.
	Forwarded *bool `json:"forwarded,omitempty"`

	// Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
	Important *bool `json:"important,omitempty"`

	// Mention everyone in the group without listing them.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention. Write `@` and their number in the text where the name should appear.
	Mentions []Address `json:"mentions,omitempty"`

	// Your own data about this message. It comes back with the message and in its webhooks.
	Metadata any `json:"metadata,omitempty"`

	// The answers people choose from, 2 to 12.
	Options []string `json:"options"`

	// What you ask.
	Question string `json:"question"`

	// The id of the message this one answers.
	ReplyTo *string `json:"reply_to,omitempty"`

	// Unix time in seconds to send the message at. It is sent at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To Destination `json:"to"`

	// Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// Send anything WhatsApp can carry, written in the form of WhatsApp's own protocol. `messages.raw` shows the form of a message you have.
type SendRaw struct {
	// Send it at once, also outside the sending hours of this device. For a login code, for example.
	AnyHour *bool `json:"any_hour,omitempty"`

	// A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
	ByPerson *bool `json:"by_person,omitempty"`

	// The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	// Show the message as forwarded.
	Forwarded *bool `json:"forwarded,omitempty"`

	// Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
	Important *bool `json:"important,omitempty"`

	// Mention everyone in the group without listing them.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention. Write `@` and their number in the text where the name should appear.
	Mentions []Address `json:"mentions,omitempty"`

	// Such as `{"extendedTextMessage": {"text": "Hello"}}`. Bytes are base64. It goes out as it is, without mentions or an answer added.
	Message any `json:"message"`

	// Your own data about this message. It comes back with the message and in its webhooks.
	Metadata any `json:"metadata,omitempty"`

	// The id of the message this one answers.
	ReplyTo *string `json:"reply_to,omitempty"`

	// Unix time in seconds to send the message at. It is sent at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To Destination `json:"to"`

	// Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// Plan a call that people can say yes to. `messages.call_off` takes it back.
type SendScheduledCall struct {
	// Send it at once, also outside the sending hours of this device. For a login code, for example.
	AnyHour *bool `json:"any_hour,omitempty"`

	// A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
	ByPerson *bool `json:"by_person,omitempty"`

	// Set when it was called off, which `messages.call_off` does.
	Canceled *bool `json:"canceled,omitempty"`

	// The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	// Show the message as forwarded.
	Forwarded *bool `json:"forwarded,omitempty"`

	// Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
	Important *bool `json:"important,omitempty"`

	// Mention everyone in the group without listing them.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention. Write `@` and their number in the text where the name should appear.
	Mentions []Address `json:"mentions,omitempty"`

	// Your own data about this message. It comes back with the message and in its webhooks.
	Metadata any `json:"metadata,omitempty"`

	// The id of the message this one answers.
	ReplyTo *string `json:"reply_to,omitempty"`

	// Unix time in seconds to send the message at. It is sent at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// Unix time in seconds.
	StartsAt int64 `json:"starts_at"`

	// A bold line above the text.
	Title string `json:"title"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To Destination `json:"to"`

	// Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// A call with pictures.
	Video *bool `json:"video,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// Send a sticker. Images, GIFs and short videos are converted.
type SendSticker struct {
	// Send it at once, also outside the sending hours of this device. For a login code, for example.
	AnyHour *bool `json:"any_hour,omitempty"`

	// A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
	ByPerson *bool `json:"by_person,omitempty"`

	// The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	File Media `json:"file"`

	// Show the message as forwarded.
	Forwarded *bool `json:"forwarded,omitempty"`

	// Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
	Important *bool `json:"important,omitempty"`

	// Mention everyone in the group without listing them.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention. Write `@` and their number in the text where the name should appear.
	Mentions []Address `json:"mentions,omitempty"`

	// Your own data about this message. It comes back with the message and in its webhooks.
	Metadata any `json:"metadata,omitempty"`

	// The id of the message this one answers.
	ReplyTo *string `json:"reply_to,omitempty"`

	// Unix time in seconds to send the message at. It is sent at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To Destination `json:"to"`

	// Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// Send a template that Meta approved, the only way to write first with a number on the official API. `cloud.templates` lists them.
type SendTemplate struct {
	// Send it at once, also outside the sending hours of this device. For a login code, for example.
	AnyHour *bool `json:"any_hour,omitempty"`

	// A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
	ByPerson *bool `json:"by_person,omitempty"`

	// What fills the blanks, in Meta's own form: `[{"type": "body", "parameters": [{"type": "text", "text": "Ben"}]}]`.
	Components []any `json:"components,omitempty"`

	// The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	// Show the message as forwarded.
	Forwarded *bool `json:"forwarded,omitempty"`

	// Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
	Important *bool `json:"important,omitempty"`

	// The language of the template as Meta writes it, such as `id` or `en_US`.
	Language string `json:"language"`

	// Mention everyone in the group without listing them.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention. Write `@` and their number in the text where the name should appear.
	Mentions []Address `json:"mentions,omitempty"`

	// Your own data about this message. It comes back with the message and in its webhooks.
	Metadata any `json:"metadata,omitempty"`

	// The name of the template, from `cloud.templates`.
	Name string `json:"name"`

	// The id of the message this one answers.
	ReplyTo *string `json:"reply_to,omitempty"`

	// Unix time in seconds to send the message at. It is sent at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To Destination `json:"to"`

	// Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// Send a text message to a person, group or channel.
type SendText struct {
	// Send it at once, also outside the sending hours of this device. For a login code, for example.
	AnyHour *bool `json:"any_hour,omitempty"`

	// A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
	ByPerson *bool `json:"by_person,omitempty"`

	// The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	// Show the message as forwarded.
	Forwarded *bool `json:"forwarded,omitempty"`

	// Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
	Important *bool `json:"important,omitempty"`

	// Show a preview of the first link in the text.
	LinkPreview *bool `json:"link_preview,omitempty"`

	// Mention everyone in the group without listing them.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention. Write `@` and their number in the text where the name should appear.
	Mentions []Address `json:"mentions,omitempty"`

	// Your own data about this message. It comes back with the message and in its webhooks.
	Metadata any `json:"metadata,omitempty"`

	// The id of the message this one answers.
	ReplyTo *string `json:"reply_to,omitempty"`

	// Unix time in seconds to send the message at. It is sent at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// The words. `*bold*`, `_italic_`, `~struck~` and `` `code` `` work as in the app.
	Text string `json:"text"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To Destination `json:"to"`

	// Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// Send a video.
type SendVideo struct {
	// Send it at once, also outside the sending hours of this device. For a login code, for example.
	AnyHour *bool `json:"any_hour,omitempty"`

	// A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
	ByPerson *bool `json:"by_person,omitempty"`

	// The words under the file. The marks for bold and italic work here too.
	Caption *string `json:"caption,omitempty"`

	// Shrink it to 1280 pixels first, like the phone app does.
	Compress *bool `json:"compress,omitempty"`

	// The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	File Media `json:"file"`

	// Show the message as forwarded.
	Forwarded *bool `json:"forwarded,omitempty"`

	// Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
	Important *bool `json:"important,omitempty"`

	// Mention everyone in the group without listing them.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention. Write `@` and their number in the text where the name should appear.
	Mentions []Address `json:"mentions,omitempty"`

	// Your own data about this message. It comes back with the message and in its webhooks.
	Metadata any `json:"metadata,omitempty"`

	// The id of the message this one answers.
	ReplyTo *string `json:"reply_to,omitempty"`

	// Unix time in seconds to send the message at. It is sent at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To Destination `json:"to"`

	// Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// It opens once and is gone.
	ViewOnce *bool `json:"view_once,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// Send a round video note.
type SendVideoNote struct {
	// Send it at once, also outside the sending hours of this device. For a login code, for example.
	AnyHour *bool `json:"any_hour,omitempty"`

	// A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
	ByPerson *bool `json:"by_person,omitempty"`

	// The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	File Media `json:"file"`

	// Show the message as forwarded.
	Forwarded *bool `json:"forwarded,omitempty"`

	// Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
	Important *bool `json:"important,omitempty"`

	// Mention everyone in the group without listing them.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention. Write `@` and their number in the text where the name should appear.
	Mentions []Address `json:"mentions,omitempty"`

	// Your own data about this message. It comes back with the message and in its webhooks.
	Metadata any `json:"metadata,omitempty"`

	// The id of the message this one answers.
	ReplyTo *string `json:"reply_to,omitempty"`

	// Unix time in seconds to send the message at. It is sent at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To Destination `json:"to"`

	// Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// Send a voice note. Any audio file is converted.
type SendVoice struct {
	// Send it at once, also outside the sending hours of this device. For a login code, for example.
	AnyHour *bool `json:"any_hour,omitempty"`

	// A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
	ByPerson *bool `json:"by_person,omitempty"`

	// The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	File Media `json:"file"`

	// Show the message as forwarded.
	Forwarded *bool `json:"forwarded,omitempty"`

	// Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
	Important *bool `json:"important,omitempty"`

	// Mention everyone in the group without listing them.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention. Write `@` and their number in the text where the name should appear.
	Mentions []Address `json:"mentions,omitempty"`

	// Your own data about this message. It comes back with the message and in its webhooks.
	Metadata any `json:"metadata,omitempty"`

	// The id of the message this one answers.
	ReplyTo *string `json:"reply_to,omitempty"`

	// Unix time in seconds to send the message at. It is sent at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To Destination `json:"to"`

	// Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// It opens once and is gone.
	ViewOnce *bool `json:"view_once,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// The message that WhatsApp accepted.
type Sent struct {
	ID string `json:"id"`
}

type ServerInfo struct {
	// The kind of processor, such as `x86_64`, `aarch64` or `arm`.
	Arch string `json:"arch"`

	// Whether sound and video can be converted here, which needs ffmpeg. Pictures always can.
	CanConvert bool `json:"can_convert"`

	// Whether a speech server is set, for `speech.say` and for writing down what people say.
	CanSpeak bool `json:"can_speak"`

	// Whether `server.update` works here. It needs Linux on a 64-bit Intel, AMD or ARM processor or on 32-bit ARM.
	CanUpdate bool `json:"can_update"`

	// The address with a certificate of its own, from `WAVEPOST_HTTPS`, once that works.
	HttpsAddress *string `json:"https_address"`

	// The largest file it takes, in bytes.
	MaxFileBytes int64 `json:"max_file_bytes"`

	// The same for a day. Nothing means that it grows with the age of the number: 20 on the first day, 400 after two weeks, no limit after a month. 0 means no limit.
	NewChatsPerDay *int64 `json:"new_chats_per_day"`

	// How many people a number may write to for the first time in a minute, when its own settings do not say it.
	NewChatsPerMinute int64 `json:"new_chats_per_minute"`

	Os string `json:"os"`

	// A newer version, when one is out.
	Update *Release `json:"update"`

	// When the newest version was looked up, which happens once a day. Nothing when that is turned off, or nobody answered yet.
	UpdateCheckedAt *int64 `json:"update_checked_at"`

	// The last update that did not come up, after which the version before went on.
	UpdateFailed *Failed `json:"update_failed"`

	Version string `json:"version"`

	// The version of WhatsApp Web that this one was made for. It follows newer ones by itself.
	WhatsappWebVersion string `json:"whatsapp_web_version"`
}

// The program that answers. `type` says which one.
type Service struct {
	// One of practice, http, n8n, typebot, dify, flowise, openai, langflow, a2a, dialogflow, voiceflow, botpress, rasa, direct_line.
	Type string `json:"type"`

	Headers map[string]string `json:"headers,omitempty"`

	Key *string `json:"key,omitempty"`

	URL *string `json:"url,omitempty"`

	// For basic authentication.
	User *string `json:"user,omitempty"`

	// The public name of the flow: the last part of its address.
	Typebot *string `json:"typebot,omitempty"`

	App *DifyApp `json:"app,omitempty"`

	// The input of a workflow or completion app that takes the message. `query` when left out.
	Input *string `json:"input,omitempty"`

	// The output of a workflow that holds the answer. Its first text when left out.
	Output *string `json:"output,omitempty"`

	API *OpenaiApi `json:"api,omitempty"`

	// Who the bot is and what it knows. Places such as `{{name}}` are filled in.
	Instructions *string `json:"instructions,omitempty"`

	// Let the bot hand the chat to a person by itself.
	MayCallPerson *bool `json:"may_call_person,omitempty"`

	Model *string `json:"model,omitempty"`

	// Sent along with each request, such as `{"temperature": 0.3}` or a saved `prompt`.
	More map[string]any `json:"more,omitempty"`

	// How many earlier messages of the conversation it reads each time. 20 when left out.
	Remember *int64 `json:"remember,omitempty"`

	// What the bot may ask your programs while it thinks of an answer.
	Tools []Tool `json:"tools,omitempty"`

	// For CX: `projects/…/locations/…/agents/…`. Leave it out for ES.
	Agent *string `json:"agent,omitempty"`

	// Such as `en` or `id`. `en` when left out.
	Language *string `json:"language,omitempty"`

	// `production` when left out.
	Version *string `json:"version,omitempty"`
}

// The program that answers. `type` says which one.
type ServiceAnswer struct {
	// One of practice, http, n8n, typebot, dify, flowise, openai, langflow, a2a, dialogflow, voiceflow, botpress, rasa, direct_line.
	Type string `json:"type"`

	Headers map[string]string `json:"headers,omitempty"`

	Key *string `json:"key,omitempty"`

	URL *string `json:"url,omitempty"`

	// For basic authentication.
	User *string `json:"user,omitempty"`

	// The public name of the flow: the last part of its address.
	Typebot *string `json:"typebot,omitempty"`

	App *DifyApp `json:"app,omitempty"`

	// The input of a workflow or completion app that takes the message. `query` when left out.
	Input *string `json:"input,omitempty"`

	// The output of a workflow that holds the answer. Its first text when left out.
	Output *string `json:"output,omitempty"`

	API *OpenaiApi `json:"api,omitempty"`

	// Who the bot is and what it knows. Places such as `{{name}}` are filled in.
	Instructions *string `json:"instructions,omitempty"`

	// Let the bot hand the chat to a person by itself.
	MayCallPerson *bool `json:"may_call_person,omitempty"`

	Model *string `json:"model,omitempty"`

	// Sent along with each request, such as `{"temperature": 0.3}` or a saved `prompt`.
	More map[string]any `json:"more,omitempty"`

	// How many earlier messages of the conversation it reads each time. 20 when left out.
	Remember *int64 `json:"remember,omitempty"`

	// What the bot may ask your programs while it thinks of an answer.
	Tools []ToolAnswer `json:"tools,omitempty"`

	// For CX: `projects/…/locations/…/agents/…`. Leave it out for ES.
	Agent *string `json:"agent,omitempty"`

	// Such as `en` or `id`. `en` when left out.
	Language *string `json:"language,omitempty"`

	// `production` when left out.
	Version *string `json:"version,omitempty"`
}

type SetProxy struct {
	// Such as `socks5://user:password@host:1080`. Also http and https. Nothing removes it, and the number goes through one of the shared list again. `direct` goes without any proxy, whatever the list holds.
	Proxy *string `json:"proxy,omitempty"`
}

type Several struct {
	// The ids. Leave it out for every device that this key may use.
	Devices []string `json:"devices,omitempty"`
}

type SheetScript struct {
	// The text to paste under Extensions, Apps Script in the sheet.
	Script string `json:"script"`

	// For the field `secret` of the webhook with the form `google_sheets`.
	Secret string `json:"secret"`
}

// A tab of a connected Google Sheet. Its first line names the columns, and one of them is `phone`.
type SheetTab struct {
	// The name of the tab.
	Tab string `json:"tab"`

	// The id of the webhook with the form `google_sheets`.
	Webhook string `json:"webhook"`
}

type SignUp struct {
	// The id of your app at Meta.
	AppID string `json:"app_id"`

	// The secret of your app at Meta.
	AppSecret string `json:"app_secret"`

	// The code that the sign-up window of Meta gave to your page. It works for 30 seconds.
	Code string `json:"code"`

	// Another address for Meta's API, for a proxy of your own or for tests.
	Server *string `json:"server,omitempty"`
}

// Why a bot leaves a message alone. One of words, hours.
type Silent = string

// What the other side hears from the first second. One of silence, tone, client.
type Sound = string

type Start struct {
	// Hang up when the file is over.
	HangUpAfter *bool `json:"hang_up_after,omitempty"`

	// A sound file that plays once the call is answered, at most 10 minutes.
	Play *Media `json:"play,omitempty"`

	// Record both sides from the answer on. Set it only when everyone on the call agreed.
	RecordWithConsent *bool `json:"record_with_consent,omitempty"`

	// Words to speak once the call is answered, instead of a file. They need a speech server in the settings.
	Say *string `json:"say,omitempty"`

	Sound *Sound `json:"sound,omitempty"`

	To Address `json:"to"`

	// Pictures need a client on both sockets, so `sound` must be `client`.
	Video *bool `json:"video,omitempty"`

	// The voice for `say`, one of `speech.voices`.
	Voice *string `json:"voice,omitempty"`
}

// One of ended, calling, ringing, connecting, active.
type State = string

type Stats struct {
	// The chats with the most messages.
	Busiest []Busy `json:"busiest"`

	// Chats with at least one message in this time.
	Chats int64 `json:"chats"`

	// Of those that were to be sent.
	Failed int64 `json:"failed"`

	// All messages by hour of the day, 24 numbers that begin at midnight.
	Hours []int64 `json:"hours"`

	// How many of each kind, such as `text` or `image`.
	Kinds map[string]int64 `json:"kinds"`

	Received int64 `json:"received"`

	Sent int64 `json:"sent"`

	// Unix seconds.
	Since int64 `json:"since"`

	// Every day or hour of the time, the oldest first, also those without a message.
	Times []Period `json:"times"`

	// For one group: who wrote most.
	Writers []Busy `json:"writers,omitempty"`
}

type StatusFile struct {
	// Who can see it. Everyone in the address book when left out.
	Audience []Address `json:"audience,omitempty"`

	// The words under the file. The marks for bold and italic work here too.
	Caption *string `json:"caption,omitempty"`

	File Media `json:"file"`

	// Post it in the status of this group. Its members see it, and `audience` stays empty.
	Group *Address `json:"group,omitempty"`

	// Let the people who see it share it further.
	Reshare *bool `json:"reshare,omitempty"`

	// Unix time in seconds to post it at. It is posted at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

type StatusText struct {
	// Who can see it. Everyone in the address book when left out.
	Audience []Address `json:"audience,omitempty"`

	// The colour behind the text, such as `#1F7A5C`.
	Background *string `json:"background,omitempty"`

	// The colour of the text. White when left out.
	Color *string `json:"color,omitempty"`

	// The letters of the status.
	Font *Font `json:"font,omitempty"`

	// Post it in the status of this group. Its members see it, and `audience` stays empty.
	Group *Address `json:"group,omitempty"`

	// Show the page behind the first link in the text, with its picture.
	LinkPreview *bool `json:"link_preview,omitempty"`

	// Let the people who see it share it further.
	Reshare *bool `json:"reshare,omitempty"`

	// Unix time in seconds to post it at. It is posted at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// The words of the status.
	Text string `json:"text"`

	// Wait up to this many seconds for WhatsApp's answer.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

type StatusVoice struct {
	// Who can hear it. Everyone in the address book when left out.
	Audience []Address `json:"audience,omitempty"`

	File Media `json:"file"`

	// Post it in the status of this group. Its members see it, and `audience` stays empty.
	Group *Address `json:"group,omitempty"`

	// Let the people who see it share it further.
	Reshare *bool `json:"reshare,omitempty"`

	// Unix time in seconds to post it at. It is posted at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

type Step struct {
	// Milliseconds since the message came in.
	AfterMs int64 `json:"after_ms"`

	At int64 `json:"at"`

	// `queued`, `sending`, `accepted`, `delivered`, `read` or `failed`.
	State string `json:"state"`

	// Why it waits or failed.
	Why *string `json:"why,omitempty"`
}

// One step of an answer, as the person will see it.
type Step2 struct {
	Content *ContentAnswer `json:"content,omitempty"`

	// One of message, wait, person, end.
	Type string `json:"type"`

	Seconds *float64 `json:"seconds,omitempty"`
}

type ContentAnswer2 struct {
	// Show a preview of the first link in the text.
	LinkPreview *bool `json:"link_preview,omitempty"`

	Text *string `json:"text,omitempty"`

	// One of text, link, image, video, gif, video_note, voice, audio, document, sticker, location, live_location, contacts, poll, quiz, event, list, buttons, carousel, product, products, catalog, order, bill, order_status, invoice, payment_request, scheduled_call, channel_invite, raw, group_invite, channel_admin_invite, album, phone_request, location_request, template, flow, other, unreadable, choice.
	Type string `json:"type"`

	Description *string `json:"description,omitempty"`

	Picture *MediaAnswer `json:"picture,omitempty"`

	Title *string `json:"title,omitempty"`

	URL *string `json:"url,omitempty"`

	Caption *string `json:"caption,omitempty"`

	// Shrink it to 1280 pixels first, like the phone app does.
	Compress *bool `json:"compress,omitempty"`

	File *MediaAnswer `json:"file,omitempty"`

	ViewOnce *bool `json:"view_once,omitempty"`

	Address *string `json:"address,omitempty"`

	Latitude *float64 `json:"latitude,omitempty"`

	Longitude *float64 `json:"longitude,omitempty"`

	Name *string `json:"name,omitempty"`

	AccuracyMeters *int64 `json:"accuracy_meters,omitempty"`

	// Direction in degrees from north.
	Heading *int64 `json:"heading,omitempty"`

	// Counts up with every update of the same live location.
	Sequence *int64 `json:"sequence,omitempty"`

	// Meters per second.
	Speed *float64 `json:"speed,omitempty"`

	Contacts []ContactCard `json:"contacts,omitempty"`

	// How many answers one person may pick. One when left out.
	Choices *int64 `json:"choices,omitempty"`

	EndsAt *int64 `json:"ends_at,omitempty"`

	// The people in the chat do not see who voted for what. You still do.
	HiddenVoters *bool `json:"hidden_voters,omitempty"`

	Options []string `json:"options,omitempty"`

	Question *string `json:"question,omitempty"`

	// The right answer, written exactly like in `options`.
	Correct *string `json:"correct,omitempty"`

	// Set when it was called off, which `messages.call_off` does.
	Canceled *bool `json:"canceled,omitempty"`

	// Let people bring guests.
	ExtraGuests *bool `json:"extra_guests,omitempty"`

	JoinLink *string `json:"join_link,omitempty"`

	Place *Place `json:"place,omitempty"`

	// Unix time in seconds.
	StartsAt *int64 `json:"starts_at,omitempty"`

	// The text on the button that opens the form.
	Button *string `json:"button,omitempty"`

	Footer *string `json:"footer,omitempty"`

	Sections any `json:"sections,omitempty"`

	Buttons []Button `json:"buttons,omitempty"`

	// 2 to 10 cards.
	Cards []CardAnswer `json:"cards,omitempty"`

	Currency *string `json:"currency,omitempty"`

	// The business that owns the catalog.
	Owner *Address `json:"owner,omitempty"`

	Price *float64 `json:"price,omitempty"`

	ProductID *string `json:"product_id,omitempty"`

	// Lower than the price, which is then shown crossed out.
	SalePrice *float64 `json:"sale_price,omitempty"`

	Items any `json:"items,omitempty"`

	// The id of the order.
	Order *string `json:"order,omitempty"`

	// The business that sells them.
	Seller *string `json:"seller,omitempty"`

	Token *string `json:"token,omitempty"`

	// The total times 1000.
	Total1000 *int64 `json:"total_1000,omitempty"`

	Bill *BillAnswer `json:"bill,omitempty"`

	Note *string `json:"note,omitempty"`

	// The `reference` of the bill.
	Reference *string `json:"reference,omitempty"`

	Status *OrderStep `json:"status,omitempty"`

	Amount *float64 `json:"amount,omitempty"`

	ExpiresAt *int64 `json:"expires_at,omitempty"`

	Video *bool `json:"video,omitempty"`

	Channel *Address `json:"channel,omitempty"`

	// Such as `{"extendedTextMessage": {"text": "Hello"}}`. Bytes are base64. It goes out as it is, without mentions or an answer added.
	Message any `json:"message,omitempty"`

	// The code at the end of the invite link, or the one a group operation returned for this person.
	Code *string `json:"code,omitempty"`

	Group *Address `json:"group,omitempty"`

	// What fills the blanks, in Meta's own form: `[{"type": "body", "parameters": [{"type": "text", "text": "Ben"}]}]`.
	Components []any `json:"components,omitempty"`

	// The language of the template as Meta writes it, such as `id` or `en_US`.
	Language *string `json:"language,omitempty"`

	// What the first screen gets to show.
	Data any `json:"data,omitempty"`

	// Send a flow that is not published yet, to try it.
	Draft *bool `json:"draft,omitempty"`

	// The id of the flow, or its name.
	Flow *string `json:"flow,omitempty"`

	// The first screen. Without it, the endpoint of the flow is asked.
	Screen *string `json:"screen,omitempty"`

	Kind *string `json:"kind,omitempty"`

	Reason *string `json:"reason,omitempty"`

	// Where it was picked: `list`, `buttons`, `template` or `interactive`.
	From *string `json:"from,omitempty"`

	ID *string `json:"id,omitempty"`
}

type Stored struct {
	// Use it as `{"id": ...}` wherever an operation takes a file.
	ID string `json:"id"`

	Mime string `json:"mime"`

	Size int64 `json:"size"`
}

type Story struct {
	Message Message `json:"message"`

	// What you can do now, in words.
	Next string `json:"next"`

	Steps []Step `json:"steps"`

	// What your webhooks were told about it, newest first.
	Webhooks []Delivery `json:"webhooks"`
}

// How the text of a status update looks. Colours are 0xAARRGGBB.
type Style struct {
	Background int64 `json:"background"`

	Color int64 `json:"color"`

	Font Font `json:"font"`
}

type Switched struct {
	Error *string `json:"error,omitempty"`

	ID string `json:"id"`

	Ok bool `json:"ok"`
}

type SystemMetrics struct {
	// Only inside a container.
	ContainerMemoryBytes *int64 `json:"container_memory_bytes"`

	ContainerMemoryLimitBytes *int64 `json:"container_memory_limit_bytes"`

	// Processor time used since the start.
	CpuSeconds float64 `json:"cpu_seconds"`

	DiskFreeBytes int64 `json:"disk_free_bytes"`

	DiskTotalBytes int64 `json:"disk_total_bytes"`

	// How many files of messages are on this disk.
	Files int64 `json:"files"`

	// The size of `database`, `sessions` and `media`, at most a minute old.
	Folders map[string]int64 `json:"folders"`

	MemoryBytes int64 `json:"memory_bytes"`

	Threads int64 `json:"threads"`
}

// One tag and the devices that carry it.
type Tag struct {
	Devices []string `json:"devices"`

	Tag string `json:"tag"`
}

// Where a bot and one chat stand.
type Talk struct {
	// The bot that answers. Empty when none does and the chat is only paused.
	Bot *string `json:"bot"`

	BotName *string `json:"bot_name"`

	Chat string `json:"chat"`

	// The answers the bot waits for, when it gave some to pick from.
	Choices []string `json:"choices"`

	// Names this conversation towards the program. The next one gets another.
	Conversation string `json:"conversation"`

	LastAt int64 `json:"last_at"`

	// The name of the person or group, when one is known.
	Name *string `json:"name"`

	Paused bool `json:"paused"`

	// `person` when your side wrote, `request` for the API, `word` for a word, `bot` when the bot called a person, `ended` for the time between two conversations, `too_many` when two robots seem to talk.
	PausedBy *string `json:"paused_by"`

	// When the pause ends, in unix seconds. Empty when it lasts until somebody ends it.
	PausedUntil *int64 `json:"paused_until"`

	StartedAt int64 `json:"started_at"`

	Variables map[string]any `json:"variables"`
}

type Tally struct {
	Count int64 `json:"count"`

	Option string `json:"option"`

	Voters []string `json:"voters"`
}

type Template struct {
	Content ContentAnswer `json:"content"`

	ID string `json:"id"`

	UpdatedAt int64 `json:"updated_at"`

	// The names to fill in.
	Variables []string `json:"variables"`
}

type Tested struct {
	// Its place in the list of deliveries.
	Delivery *int64 `json:"delivery"`

	Error *string `json:"error"`

	Ok bool `json:"ok"`

	Status *int64 `json:"status"`

	TookMs int64 `json:"took_ms"`
}

// One of archive, delete, read, clear.
type ToAll = string

// A question the bot may ask one of your programs.
type Tool struct {
	// When to use it, for the bot.
	Description string `json:"description"`

	Headers map[string]string `json:"headers,omitempty"`

	// Letters, digits and `_`, such as `find_order`.
	Name string `json:"name"`

	// JSON Schema of what the bot has to fill in.
	Parameters map[string]any `json:"parameters,omitempty"`

	// Gets a POST with what the bot filled in and who is writing. Its answer goes to the bot.
	URL string `json:"url"`
}

// A question the bot may ask one of your programs.
type ToolAnswer struct {
	// When to use it, for the bot.
	Description string `json:"description"`

	Headers map[string]string `json:"headers"`

	// Letters, digits and `_`, such as `find_order`.
	Name string `json:"name"`

	// JSON Schema of what the bot has to fill in.
	Parameters map[string]any `json:"parameters"`

	// Gets a POST with what the bot filled in and who is writing. Its answer goes to the bot.
	URL string `json:"url"`
}

// A message to try the rules with.
type Trial struct {
	// As if it was written in a group.
	Group *bool `json:"group,omitempty"`

	// What somebody would write.
	Text string `json:"text"`
}

// What one rule does with the message of a trial.
type Tried struct {
	Fits bool `json:"fits"`

	ID string `json:"id"`

	Name string `json:"name"`

	// What would go out.
	Reply *ContentAnswer `json:"reply"`

	// Why it stays quiet.
	Why *string `json:"why"`
}

// What a bot answered to a test.
type Tried2 struct {
	// Send it with the next text to go on with this conversation.
	Conversation string `json:"conversation"`

	// Set when the bot would leave such a message alone, and why. Nothing was asked then. Send `anyway` to ask. One of words, hours.
	Silent *string `json:"silent,omitempty"`

	Steps []Step2 `json:"steps"`

	TookMs int64 `json:"took_ms"`
}

// One attempt to hand an event over. Without an error the receiver took it.
type Try struct {
	// When it began, in Unix seconds.
	At int64 `json:"at"`

	Error *string `json:"error"`

	// Nothing when no answer came, and for a queue server, which knows no status codes.
	Status *int64 `json:"status"`

	TookMs int64 `json:"took_ms"`
}

type TryCode struct {
	// What the person typed. Spaces do not matter.
	Code string `json:"code"`

	// The phone number the code went to.
	To Address `json:"to"`
}

type Unlinked struct {
	Ok bool `json:"ok"`

	// WhatsApp did not confirm the goodbye, because the device was offline for example. The phone goes on listing it.
	StillOnPhone bool `json:"still_on_phone"`

	Todo *string `json:"todo,omitempty"`
}

// A number nobody used for a while.
type Unused struct {
	ID string `json:"id"`

	JID *string `json:"jid"`

	// The time of its last message, or when it was added.
	LastUsedAt int64 `json:"last_used_at"`
}

type Upload struct {
	File Media `json:"file"`
}

type VerifyCode struct {
	// The digits that came by SMS or by voice.
	Code string `json:"code"`
}

type Voice struct {
	Gender *string `json:"gender"`

	// What to give as `voice`.
	ID string `json:"id"`

	// Such as `id-ID`.
	Language *string `json:"language"`

	Name *string `json:"name"`
}

// A message that waits for a person.
type Waiting struct {
	// The name of the key that wants to send it. Empty when the key is gone.
	Key string `json:"key"`

	Message Message `json:"message"`
}

// What a webhook wants. Kept as JSON, so a new filter needs no change of the table.
type Webhook struct {
	// Accept a certificate that cannot be verified. Only for a receiver on your own network.
	AcceptInvalidCertificate bool `json:"accept_invalid_certificate"`

	// Only events of these chats. Empty means every chat.
	Chats []Address `json:"chats"`

	// Wait this many seconds after a message for more of the same chat, and give them in one event. Its `payload` is the first message, and `payload.messages` holds all of them. After a minute the event goes out in any case.
	CollectSeconds int64 `json:"collect_seconds"`

	CreatedAt int64 `json:"created_at"`

	// Nothing means every device.
	Device *string `json:"device"`

	// Put the file of a message into its event as base64 when it is at most this many megabytes. Zero puts in none.
	EmbedFilesMb int64 `json:"embed_files_mb"`

	// Put the message as WhatsApp sent it into its event as `payload.raw`, in the same JSON that `messages.raw` gives, where bytes are base64. Missing when `messages.raw` has nothing for it either.
	EmbedRaw bool `json:"embed_raw"`

	// Put the name of the event behind the address, such as `/messages-upsert`. Only with the form of Evolution API.
	EventInAddress bool `json:"event_in_address"`

	// Event names, or `message.*` for a group of them. Empty means every event but `message.sent`, so that a bot that answers everything never answers itself.
	Events []string `json:"events"`

	// Whose form the events have. With `evolution_api` a receiver that was written for Evolution API goes on without a change, and `events` takes its names, such as `MESSAGES_UPSERT`. With `waha` the same goes for WAHA and names such as `message.any`, with `openwa` for OpenWA and names such as `message.received`, and with `wuzapi` or `wuzapi_json` for WuzAPI and names such as `ReadReceipt`. With `google_sheets` every message that came or went is a row in your Google Sheet: `url` is the address of the script in it and `secret` the key in that script.
	Form Form `json:"form"`

	// Set by `WAVEPOST_WEBHOOK`, so it is changed there. It hears every device that has no webhook of its own.
	FromEnvironment *bool `json:"from_environment,omitempty"`

	HasSecret bool `json:"has_secret"`

	// Extra headers for the receiver, such as an authorization.
	Headers map[string]string `json:"headers"`

	ID string `json:"id"`

	// Only messages of these kinds, such as `text` or `image`. Empty means every kind. Other events are not affected.
	Kinds []string `json:"kinds"`

	// How the newest call that was tried went.
	Last *Last `json:"last,omitempty"`

	// Take one event and no more, for a program that asks something and waits for the answer. The webhook is gone when that event was delivered or given up.
	Once bool `json:"once"`

	// Pause this webhook by itself when this many events in a row could not be delivered. Zero never does. What comes meanwhile waits for up to a week, and one event is tried again at least every five minutes. When it is taken, all go on in their order. Saving the webhook, for example with `paused: false`, lets them go on at once.
	PauseAfterFailures int64 `json:"pause_after_failures"`

	Paused bool `json:"paused"`

	// Set while it pauses by itself, see `pause_after_failures`.
	PausedByFailures *Pause `json:"paused_by_failures,omitempty"`

	// How many times an event is sent again when the receiver does not take it. Zero means one try and no more. Left out, it is ten times within about a day.
	Retries *int64 `json:"retries"`

	// Wait equally long before every new try: `retry_wait_seconds`, or five seconds without it.
	RetrySameWait bool `json:"retry_same_wait"`

	// Seconds before the second try. Each later wait is twice as long as the one before, up to eight hours. Left out, the waits go from five seconds to eight hours.
	RetryWaitSeconds *int64 `json:"retry_wait_seconds"`

	// Signs every request. The server's own secret is used when you leave it out.
	Secret *string `json:"secret"`

	SkipChannels bool `json:"skip_channels"`

	// Leave out chats with one person.
	SkipDirect bool `json:"skip_direct"`

	SkipGroups bool `json:"skip_groups"`

	// Leave out what this number sent itself.
	SkipOwn bool `json:"skip_own"`

	SkipStatuses bool `json:"skip_statuses"`

	// Gone after this moment, in Unix seconds.
	Until *int64 `json:"until"`

	// Where to send the events. Several addresses are separated by commas. A queue server can stand here too: `amqp://user:password@host/vhost?queue=name` for RabbitMQ, `nats://host/subject`, `kafka://host/topic`, `sqs://key:secret@sqs.region.amazonaws.com/account/queue` or `pusher://key:secret@host/app`. Its password is shown as `***`, and stays as it is when you save it that way.
	URL string `json:"url"`
}

type WebhookMetrics struct {
	Delivered int64 `json:"delivered"`

	// Attempts that the receiver did not accept. Most of them succeed later.
	Refused int64 `json:"refused"`

	Waiting int64 `json:"waiting"`
}

type WhatsAppBot struct {
	// Its address, to write to it.
	ID string `json:"id"`

	Name *string `json:"name"`

	Persona string `json:"persona"`

	// The heading it stands under in the app.
	Section *string `json:"section"`
}

// Send a piece of WhatsApp's own protocol. For an `iq` the answer comes back.
type WhatsAppNode struct {
	Node Node `json:"node"`
}

// Ask WhatsApp a question by the number of its document, or change something with it.
type WhatsAppQuery struct {
	// The number of the document, such as `9926858900719341`.
	Document string `json:"document"`

	// What the document is called.
	Name *string `json:"name,omitempty"`

	// What the document asks for, as JSON.
	Variables any `json:"variables,omitempty"`
}

// One of direct, groups, everywhere.
type Where = string

type Whole struct {
	ID string `json:"id"`

	// The message in WhatsApp's own form, with its names for every field. Bytes are base64.
	Message any `json:"message"`
}

// What a webhook wants. Kept as JSON, so a new filter needs no change of the table.
type Wish struct {
	// Accept a certificate that cannot be verified. Only for a receiver on your own network.
	AcceptInvalidCertificate *bool `json:"accept_invalid_certificate,omitempty"`

	// Only events of these chats. Empty means every chat.
	Chats []Address `json:"chats,omitempty"`

	// Wait this many seconds after a message for more of the same chat, and give them in one event. Its `payload` is the first message, and `payload.messages` holds all of them. After a minute the event goes out in any case.
	CollectSeconds *int64 `json:"collect_seconds,omitempty"`

	// Put the file of a message into its event as base64 when it is at most this many megabytes. Zero puts in none.
	EmbedFilesMb *int64 `json:"embed_files_mb,omitempty"`

	// Put the message as WhatsApp sent it into its event as `payload.raw`, in the same JSON that `messages.raw` gives, where bytes are base64. Missing when `messages.raw` has nothing for it either.
	EmbedRaw *bool `json:"embed_raw,omitempty"`

	// Put the name of the event behind the address, such as `/messages-upsert`. Only with the form of Evolution API.
	EventInAddress *bool `json:"event_in_address,omitempty"`

	// Event names, or `message.*` for a group of them. Empty means every event but `message.sent`, so that a bot that answers everything never answers itself.
	Events []string `json:"events,omitempty"`

	// Whose form the events have. With `evolution_api` a receiver that was written for Evolution API goes on without a change, and `events` takes its names, such as `MESSAGES_UPSERT`. With `waha` the same goes for WAHA and names such as `message.any`, with `openwa` for OpenWA and names such as `message.received`, and with `wuzapi` or `wuzapi_json` for WuzAPI and names such as `ReadReceipt`. With `google_sheets` every message that came or went is a row in your Google Sheet: `url` is the address of the script in it and `secret` the key in that script.
	Form *Form `json:"form,omitempty"`

	// Extra headers for the receiver, such as an authorization.
	Headers map[string]string `json:"headers,omitempty"`

	// Only messages of these kinds, such as `text` or `image`. Empty means every kind. Other events are not affected.
	Kinds []string `json:"kinds,omitempty"`

	// Take one event and no more, for a program that asks something and waits for the answer. The webhook is gone when that event was delivered or given up.
	Once *bool `json:"once,omitempty"`

	// Pause this webhook by itself when this many events in a row could not be delivered. Zero never does. What comes meanwhile waits for up to a week, and one event is tried again at least every five minutes. When it is taken, all go on in their order. Saving the webhook, for example with `paused: false`, lets them go on at once.
	PauseAfterFailures *int64 `json:"pause_after_failures,omitempty"`

	Paused *bool `json:"paused,omitempty"`

	// How many times an event is sent again when the receiver does not take it. Zero means one try and no more. Left out, it is ten times within about a day.
	Retries *int64 `json:"retries,omitempty"`

	// Wait equally long before every new try: `retry_wait_seconds`, or five seconds without it.
	RetrySameWait *bool `json:"retry_same_wait,omitempty"`

	// Seconds before the second try. Each later wait is twice as long as the one before, up to eight hours. Left out, the waits go from five seconds to eight hours.
	RetryWaitSeconds *int64 `json:"retry_wait_seconds,omitempty"`

	// Signs every request. The server's own secret is used when you leave it out.
	Secret *string `json:"secret,omitempty"`

	SkipChannels *bool `json:"skip_channels,omitempty"`

	// Leave out chats with one person.
	SkipDirect *bool `json:"skip_direct,omitempty"`

	SkipGroups *bool `json:"skip_groups,omitempty"`

	// Leave out what this number sent itself.
	SkipOwn *bool `json:"skip_own,omitempty"`

	SkipStatuses *bool `json:"skip_statuses,omitempty"`

	// Gone after this moment, in Unix seconds.
	Until *int64 `json:"until,omitempty"`

	// Where to send the events. Several addresses are separated by commas. A queue server can stand here too: `amqp://user:password@host/vhost?queue=name` for RabbitMQ, `nats://host/subject`, `kafka://host/topic`, `sqs://key:secret@sqs.region.amazonaws.com/account/queue` or `pusher://key:secret@host/app`. Its password is shown as `***`, and stays as it is when you save it that way.
	URL *string `json:"url,omitempty"`
}

// When a message arrives that fits, do this. Rules are tried in the order they were made.
type Wish2 struct {
	// Where the rule counts: `direct` for chats with one person, `groups` or `everywhere`.
	Chats *Where `json:"chats,omitempty"`

	// The same person sets this rule off once in this time. 60 when left out, so two robots cannot chat for ever.
	CooldownSeconds *int64 `json:"cooldown_seconds,omitempty"`

	// Only the first message a person ever sends, for a welcome.
	FirstOnly *bool `json:"first_only,omitempty"`

	// Start this follow-up for the person. Nothing changes for somebody who is in the middle of it.
	FollowUp *string `json:"follow_up,omitempty"`

	ForwardTo *Address `json:"forward_to,omitempty"`

	// Only messages from these people.
	From []Address `json:"from,omitempty"`

	// Try the rules after this one too.
	GoOn *bool `json:"go_on,omitempty"`

	Hours *Hours `json:"hours,omitempty"`

	// Only messages of these kinds, such as `voice` or `image`. Every kind when left out.
	Kinds []string `json:"kinds,omitempty"`

	// Put this label on the chat.
	Label *string `json:"label,omitempty"`

	// The message is marked as read.
	MarkRead *bool `json:"mark_read,omitempty"`

	// `contains` one of the words, is `exact` one of them, `starts_with` one, or fits a `pattern`, a regular expression.
	Match *Match `json:"match,omitempty"`

	// So many automatic answers one chat gets in an hour, and three times as many in a day. After that the rule is quiet there, because another robot is probably answering it. 20 when left out, 0 means no limit.
	MostAnswersPerHour *int64 `json:"most_answers_per_hour,omitempty"`

	// What you call the rule in lists.
	Name *string `json:"name,omitempty"`

	// The rule stays and does nothing.
	Paused *bool `json:"paused,omitempty"`

	// Quote the message in the reply.
	Quote *bool `json:"quote,omitempty"`

	// An emoji the message gets.
	React *string `json:"react,omitempty"`

	// `{{name}}`, `{{phone}}` and `{{text}}` are filled in.
	Reply *Content `json:"reply,omitempty"`

	// Show "typing" for this long before the reply. At most 30.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// Upper and lower case count as the same. Empty means every message.
	Words []string `json:"words,omitempty"`
}

// A program that answers the people who write to this number.
type Wish3 struct {
	// Where the bot answers: `direct` for chats with one person, `groups` or `everywhere`.
	Chats *Where `json:"chats,omitempty"`

	Choices *Choices `json:"choices,omitempty"`

	// Wait until the person wrote nothing for so many seconds, and give the bot everything at once. At most 60.
	CollectSeconds *int64 `json:"collect_seconds,omitempty"`

	// Words in an answer of the bot that end the conversation, such as `#end`. The person does not see them.
	EndMark *string `json:"end_mark,omitempty"`

	// A conversation ends when nobody wrote for so many minutes. 1440 when left out, 0 means never.
	EndsAfterMinutes *int64 `json:"ends_after_minutes,omitempty"`

	// Never these people and groups.
	Except []Address `json:"except,omitempty"`

	// Where the bot's program reaches this gateway, such as `https://whatsapp.example.com`. With it the bot gets links to the files people send. They work for a day and need no key.
	GatewayURL *string `json:"gateway_url,omitempty"`

	// Sent when a conversation ends by a word or by silence.
	Goodbye *string `json:"goodbye,omitempty"`

	Hours *Hours `json:"hours,omitempty"`

	Listen *Listen `json:"listen,omitempty"`

	// `contains` one of the words, is `exact` one of them, `starts_with` one, or fits a `pattern`, a regular expression.
	Match *Match `json:"match,omitempty"`

	// More answers than this to one chat within an hour look like two robots that talk to each other, and the bot goes quiet there for an hour. 100 when left out, 0 means no limit.
	MostAnswersPerHour *int64 `json:"most_answers_per_hour,omitempty"`

	// What you call the bot in lists. Customers do not see it.
	Name *string `json:"name,omitempty"`

	Nudge *Nudge `json:"nudge,omitempty"`

	// Sent when the bot cannot answer.
	OnFailure *string `json:"on_failure,omitempty"`

	// Only these people and groups.
	Only []Address `json:"only,omitempty"`

	// In a group, answer only when somebody mentions this number or replies to it.
	OnlyWhenNamed *bool `json:"only_when_named,omitempty"`

	// Stay silent where your side wrote the first message of the last 24 hours.
	OnlyWhenTheyStart *bool `json:"only_when_they_start,omitempty"`

	// When your side writes exactly one of these in a chat, the bot is quiet there until it is resumed.
	PauseWords []string `json:"pause_words,omitempty"`

	// The bot stays and answers nobody.
	Paused *bool `json:"paused,omitempty"`

	// Words in an answer of the bot that call a person, such as `#person`. The person does not see them.
	PersonMark *string `json:"person_mark,omitempty"`

	// Whoever writes exactly one of these gets a person. The bot is quiet from then on.
	PersonWords []string `json:"person_words,omitempty"`

	// So long the bot is quiet in a chat after a person of your side wrote there or was called. 60 when left out, 0 means it goes on at once, -1 means until it is resumed.
	QuietMinutesAfterPerson *int64 `json:"quiet_minutes_after_person,omitempty"`

	// Give emoji reactions to the bot too.
	Reactions *bool `json:"reactions,omitempty"`

	// A new conversation starts no sooner than so many minutes after the last one ended.
	RestartAfterMinutes *int64 `json:"restart_after_minutes,omitempty"`

	// When your side writes exactly one of these in a chat, the bot answers there again.
	ResumeWords []string `json:"resume_words,omitempty"`

	// The program that answers.
	Service *Service `json:"service,omitempty"`

	// Every paragraph becomes its own message.
	Split *bool `json:"split,omitempty"`

	// Whoever writes exactly one of these ends the conversation.
	StopWords []string `json:"stop_words,omitempty"`

	// Show "typing" while the bot thinks.
	Typing *bool `json:"typing,omitempty"`

	// Show "typing" for so many seconds before each message of the answer. At most 30.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// Your own values for the bot, next to what it knows about the person.
	Variables map[string]any `json:"variables,omitempty"`

	// Words that start it. Empty means every message. Bots with words come before bots without.
	Words []string `json:"words,omitempty"`
}

type Service2 struct {
	// One of practice, http, n8n, typebot, dify, flowise, openai, langflow, a2a, dialogflow, voiceflow, botpress, rasa, direct_line.
	Type string `json:"type"`

	Headers map[string]string `json:"headers,omitempty"`

	Key *string `json:"key,omitempty"`

	URL *string `json:"url,omitempty"`

	// For basic authentication.
	User *string `json:"user,omitempty"`

	// The public name of the flow: the last part of its address.
	Typebot *string `json:"typebot,omitempty"`

	App *DifyApp `json:"app,omitempty"`

	// The input of a workflow or completion app that takes the message. `query` when left out.
	Input *string `json:"input,omitempty"`

	// The output of a workflow that holds the answer. Its first text when left out.
	Output *string `json:"output,omitempty"`

	API *OpenaiApi `json:"api,omitempty"`

	// Who the bot is and what it knows. Places such as `{{name}}` are filled in.
	Instructions *string `json:"instructions,omitempty"`

	// Let the bot hand the chat to a person by itself.
	MayCallPerson *bool `json:"may_call_person,omitempty"`

	Model *string `json:"model,omitempty"`

	// Sent along with each request, such as `{"temperature": 0.3}` or a saved `prompt`.
	More map[string]any `json:"more,omitempty"`

	// How many earlier messages of the conversation it reads each time. 20 when left out.
	Remember *int64 `json:"remember,omitempty"`

	// What the bot may ask your programs while it thinks of an answer.
	Tools []Tool `json:"tools,omitempty"`

	// For CX: `projects/…/locations/…/agents/…`. Leave it out for ES.
	Agent *string `json:"agent,omitempty"`

	// Such as `en` or `id`. `en` when left out.
	Language *string `json:"language,omitempty"`

	// `production` when left out.
	Version *string `json:"version,omitempty"`
}

// What a plugin says about itself.
type WithSource struct {
	About string `json:"about"`

	CreatedAt int64 `json:"created_at"`

	// The only device it hears and uses. Nothing for all of them.
	Device *string `json:"device"`

	// The events it hears, with `message.*` for a group of them.
	Events []string `json:"events"`

	Fields []PluginField `json:"fields"`

	ID string `json:"id"`

	// Why its last run failed. Nothing once a run ends well again, or after its settings changed.
	LastError *string `json:"last_error"`

	LastErrorAt *int64 `json:"last_error_at"`

	LastSentAt *int64 `json:"last_sent_at"`

	Name string `json:"name"`

	Paused bool `json:"paused"`

	// Why WavePost paused it. Nothing when you did.
	PausedBecause *string `json:"paused_because"`

	// What it may do.
	Permissions []Scope `json:"permissions"`

	// The secrets that are filled in, by name.
	Secrets []string `json:"secrets"`

	// How many messages it has sent since it was installed.
	Sent int64 `json:"sent"`

	// Without the secrets.
	Settings map[string]any `json:"settings"`

	// Of its source.
	Sha256 string `json:"sha256"`

	Source string `json:"source"`

	UpdatedAt int64 `json:"updated_at"`

	Version string `json:"version"`

	// The settings that have to be filled in before it does anything.
	WaitsFor []string `json:"waits_for"`
}

type Words struct {
	Text string `json:"text"`
}

// The campaign has finished. No message is waiting for WhatsApp to answer. Check the recipient counts for failures or skipped entries.
type BlastCompletedPayload struct {
	// The campaign
	ID string `json:"id"`
}

// A campaign stopped by itself.
type BlastPausedPayload struct {
	// The campaign
	ID string `json:"id"`

	// Why
	Reason string `json:"reason"`
}

// A talk with a bot is over.
type BotEndedPayload struct {
	// The id of the bot
	Bot string `json:"bot"`

	// Its name
	BotName string `json:"bot_name"`

	// The chat
	ChatID string `json:"chat_id"`

	// The id of this talk
	Conversation string `json:"conversation"`

	// Why, such as `word`, `silence` or `request`
	Reason string `json:"reason"`
}

// The service behind a bot gave no answer.
type BotFailedPayload struct {
	// The id of the bot
	Bot string `json:"bot"`

	// Its name
	BotName string `json:"bot_name"`

	// The chat
	ChatID string `json:"chat_id"`

	// Why
	Error string `json:"error"`
}

// A person took over, or the bot has to be quiet.
type BotPausedPayload struct {
	// The id of the bot. Nothing when it was removed
	Bot *string `json:"bot"`

	// Its name
	BotName *string `json:"bot_name"`

	// The chat
	ChatID string `json:"chat_id"`

	// `person`, `word`, `request`, `chatwoot`, `silence` or `too_many`
	Reason string `json:"reason"`

	// Until when, in Unix seconds. Nothing when somebody has to wake it
	Until *float64 `json:"until"`
}

// The bot answers again.
type BotResumedPayload struct {
	// The id of the bot. Nothing when it was removed
	Bot *string `json:"bot"`

	// Its name
	BotName *string `json:"bot_name"`

	// The chat
	ChatID string `json:"chat_id"`

	// Why, such as `time` or `request`
	Reason string `json:"reason"`
}

// A bot began to talk with somebody.
type BotStartedPayload struct {
	// The id of the bot
	Bot string `json:"bot"`

	// Its name
	BotName string `json:"bot_name"`

	// The chat
	ChatID string `json:"chat_id"`

	// The id of this talk
	Conversation string `json:"conversation"`
}

// A call was taken, here or on the phone.
type CallAcceptPayload struct {
	// Who did it
	By string `json:"by"`

	// The id for answering, refusing and ending it
	CallID string `json:"call_id"`

	// Who calls
	From string `json:"from"`

	// The group, for a call in one
	GroupJID *string `json:"group_jid,omitempty"`

	// Why it ended
	Reason *string `json:"reason,omitempty"`

	// The kind of phone on the other side
	RemotePlatform *string `json:"remote_platform,omitempty"`

	// Its version of WhatsApp
	RemoteVersion *string `json:"remote_version,omitempty"`

	// Their name
	SenderDisplayName string `json:"sender_display_name"`

	// Where the call stands: `ringing`, `answered`, `declined`, `missed` or `ended`
	State string `json:"state"`

	// When it happened
	Timestamp string `json:"timestamp"`

	// Whether it has a picture
	Video bool `json:"video"`
}

// A call that WavePost takes part in has sound.
type CallConnectedPayload struct {
	// The id of the call
	CallID string `json:"call_id"`

	// `incoming` or `outgoing`
	Direction string `json:"direction"`

	// The person on the other side
	Peer string `json:"peer"`

	// Whether it has a picture
	Video bool `json:"video"`
}

// A call that WavePost took part in is over.
type CallEndedPayload struct {
	// The id of the call
	CallID string `json:"call_id"`

	// `incoming` or `outgoing`
	Direction string `json:"direction"`

	// The person on the other side
	Peer string `json:"peer"`

	// Why it ended
	Reason string `json:"reason"`

	// How long it was
	Seconds float64 `json:"seconds"`

	// Whether it has a picture
	Video bool `json:"video"`
}

// A call was made or taken on the phone itself, and is over. `GET /v1/devices/{device}/calls` lists them all, also those from before the link.
type CallLoggedPayload struct {
	// The id of the call
	CallID string `json:"call_id"`

	// `incoming` or `outgoing`
	Direction string `json:"direction"`

	// The person on the other side
	From string `json:"from"`

	// The group, for a call in one
	GroupJID *string `json:"group_jid"`

	// How long it was
	Seconds float64 `json:"seconds"`

	// Their name
	SenderDisplayName string `json:"sender_display_name"`

	// How it ended: `ended`, `declined`, `missed` or `unanswered`
	State string `json:"state"`

	// When it began
	Timestamp string `json:"timestamp"`

	// Whether it had a picture
	Video bool `json:"video"`
}

// Somebody calls.
type CallOfferPayload struct {
	// Whether a rule of yours refused it
	AutoRejected bool `json:"auto_rejected"`

	// The id for answering, refusing and ending it
	CallID string `json:"call_id"`

	// Who calls
	From string `json:"from"`

	// The group, for a call in one
	GroupJID *string `json:"group_jid,omitempty"`

	// Why it ended before it rang
	Reason *string `json:"reason,omitempty"`

	// The kind of phone on the other side
	RemotePlatform *string `json:"remote_platform,omitempty"`

	// Its version of WhatsApp
	RemoteVersion *string `json:"remote_version,omitempty"`

	// Their name
	SenderDisplayName string `json:"sender_display_name"`

	// Where the call stands: `ringing`, `answered`, `declined`, `missed` or `ended`
	State string `json:"state"`

	// When it happened
	Timestamp string `json:"timestamp"`

	// Whether it has a picture
	Video bool `json:"video"`
}

// The recording of a call is ready.
type CallRecordingPayload struct {
	// The call
	CallID string `json:"call_id"`

	// The file, for `media.get`
	MediaID string `json:"media_id"`

	// How long it is
	Seconds float64 `json:"seconds"`
}

// A call was refused, here or on the phone.
type CallRejectPayload struct {
	// Who did it
	By string `json:"by"`

	// The id for answering, refusing and ending it
	CallID string `json:"call_id"`

	// Who calls
	From string `json:"from"`

	// The group, for a call in one
	GroupJID *string `json:"group_jid,omitempty"`

	// Why it ended
	Reason *string `json:"reason,omitempty"`

	// The kind of phone on the other side
	RemotePlatform *string `json:"remote_platform,omitempty"`

	// Its version of WhatsApp
	RemoteVersion *string `json:"remote_version,omitempty"`

	// Their name
	SenderDisplayName string `json:"sender_display_name"`

	// Where the call stands: `ringing`, `answered`, `declined`, `missed` or `ended`
	State string `json:"state"`

	// When it happened
	Timestamp string `json:"timestamp"`

	// Whether it has a picture
	Video bool `json:"video"`
}

// A call is over.
type CallTerminatePayload struct {
	// Who did it
	By string `json:"by"`

	// The id for answering, refusing and ending it
	CallID string `json:"call_id"`

	// Who calls
	From string `json:"from"`

	// The group, for a call in one
	GroupJID *string `json:"group_jid,omitempty"`

	// Why it ended
	Reason *string `json:"reason,omitempty"`

	// The kind of phone on the other side
	RemotePlatform *string `json:"remote_platform,omitempty"`

	// Its version of WhatsApp
	RemoteVersion *string `json:"remote_version,omitempty"`

	// Their name
	SenderDisplayName string `json:"sender_display_name"`

	// Where the call stands: `ringing`, `answered`, `declined`, `missed` or `ended`
	State string `json:"state"`

	// When it happened
	Timestamp string `json:"timestamp"`

	// Whether it has a picture
	Video bool `json:"video"`
}

// A chat was read, archived, pinned, muted, cleared or deleted, on the phone or here. Only what changed is told.
type ChatChangedPayload struct {
	// Whether it is archived
	Archived *bool `json:"archived,omitempty"`

	// The names of the fields that changed
	Changes []any `json:"changes"`

	// The chat
	ChatID string `json:"chat_id"`

	// Yes when its messages were removed
	Cleared *bool `json:"cleared,omitempty"`

	// Yes when it was deleted
	Deleted *bool `json:"deleted,omitempty"`

	// How long new messages stay
	DisappearingSeconds *float64 `json:"disappearing_seconds,omitempty"`

	// Until when it is silent, in Unix seconds
	MutedUntil *float64 `json:"muted_until,omitempty"`

	// Whether it is pinned
	Pinned *bool `json:"pinned,omitempty"`

	// Whether it counts as read
	Read *bool `json:"read,omitempty"`
}

// Somebody writes, records or stopped.
type ChatPresencePayload struct {
	// The chat
	ChatID string `json:"chat_id"`

	// Who
	From string `json:"from"`

	// Their hidden id
	FromLid *string `json:"from_lid,omitempty"`

	// Whether the chat is a group
	IsGroup bool `json:"is_group"`

	// `audio` while they record, else empty
	Media string `json:"media"`

	// Their name
	SenderDisplayName string `json:"sender_display_name"`

	// `composing` or `paused`
	State string `json:"state"`
}

// Meta said something about a number on the official API that is no message: a template was approved or refused, the quality of the number changed, somebody asked for no more advertising, or a form went wrong. `data` is Meta's own text.
type CloudNewsPayload struct {
	// What it is about, by Meta's name, such as `message_template_status_update`
	About string `json:"about"`

	// What Meta said
	Data any `json:"data"`
}

// Groups came into a community or left it.
type CommunityGroupsPayload struct {
	// Who did it
	By *string `json:"by"`

	// The community
	ChatID string `json:"chat_id"`

	// The groups
	Groups []any `json:"groups"`

	// No when they left
	Linked bool `json:"linked"`

	// Why they left
	Reason *string `json:"reason"`
}

// Somebody wrote something new about themselves.
type ContactAboutPayload struct {
	// Who
	ID string `json:"id"`

	// Yes when it is empty now
	Removed bool `json:"removed"`
}

// This number blocked somebody.
type ContactBlockedPayload struct {
	// Who
	ID string `json:"id"`
}

// The favourites on the phone changed.
type ContactFavoritesPayload struct {
	// All of them now
	Ids []any `json:"ids"`
}

// Somebody moved to a new number and told WhatsApp.
type ContactNumberChangedPayload struct {
	// The new number
	ID string `json:"id"`

	// The old one
	OldID string `json:"old_id"`
}

// Somebody wants to hear from you again. Webhooks and the log.
type ContactOptedInPayload struct {
	// Who
	ChatID string `json:"chat_id"`
}

// Somebody wrote a word such as STOP. Campaigns leave them out from now on. Webhooks and the log.
type ContactOptedOutPayload struct {
	// Who
	ChatID string `json:"chat_id"`
}

// The note about somebody in WhatsApp Business changed.
type ContactPhoneNotePayload struct {
	// Who
	ID string `json:"id"`

	// The note now
	Note *string `json:"note"`
}

// Somebody has a new picture.
type ContactPicturePayload struct {
	// Who
	ID string `json:"id"`

	// Yes when they have none now
	Removed bool `json:"removed"`
}

// This number no longer blocks somebody.
type ContactUnblockedPayload struct {
	// Who
	ID string `json:"id"`
}

// The number is linked and online.
type DeviceConnectedPayload struct {
	// The number
	JID string `json:"jid"`

	// The name it shows
	Name string `json:"name"`
}

// A device was made here. It has no number yet.
type DeviceCreatedPayload struct {
}

// The connection is gone.
type DeviceDisconnectedPayload struct {
	// Whether it comes back by itself
	AutoReconnect bool `json:"auto_reconnect"`

	// The code WhatsApp gave
	Code *float64 `json:"code,omitempty"`

	// What that means
	Message *string `json:"message,omitempty"`

	// Why
	Reason string `json:"reason"`
}

// Linking did not work.
type DeviceLinkFailedPayload struct {
	// Why, as a sentence
	Message string `json:"message"`

	// Why, as a word for programs
	Reason string `json:"reason"`

	// What to do now
	Todo string `json:"todo"`
}

// The number is no longer linked and has to scan again.
type DeviceLoggedOutPayload struct {
	// The code WhatsApp gave
	Code float64 `json:"code"`

	// Why, as a sentence
	Message string `json:"message"`

	// Whether it was told while connecting
	OnConnect bool `json:"on_connect"`

	// Why, as a word for programs
	Reason string `json:"reason"`
}

// WhatsApp wants a newer version of its web client.
type DeviceOutdatedPayload struct {
	// Yes when a newer one was found and is being tried
	Retrying bool `json:"retrying"`
}

// The phone wants a passkey step while linking.
type DevicePasskeyPayload struct {
	// The code that both sides show
	Code *string `json:"code"`

	// Why it failed
	Error *string `json:"error"`

	// Which step
	Status string `json:"status"`
}

// A new code to scan. A webhook gets it only when it asks for it by name, with everything below. The live stream says when the code ends, and `GET /v1/devices/{device}/qr` gives the code.
type DeviceQRPayload struct {
	// The text inside the QR code
	Code *string `json:"code,omitempty"`

	// When it ends, in Unix seconds
	ExpiresAt float64 `json:"expires_at"`

	// Where to load it as a PNG, without a key
	Picture *string `json:"picture,omitempty"`

	// The same picture as a `data:` address
	Png *string `json:"png,omitempty"`
}

// Nobody scanned the code in time. A webhook gets it only when it asks for it by name.
type DeviceQRExpiredPayload struct {
}

// WhatsApp does not let the number start new chats, or lets it again.
type DeviceReachoutTimelockPayload struct {
	// Until when
	EndsAt *string `json:"ends_at"`

	// No when it may again
	IsActive bool `json:"is_active"`

	// The code WhatsApp gave
	Reason *string `json:"reason"`
}

// The device was removed with everything in it. This one is not in the log of deliveries, because that is gone too.
type DeviceRemovedPayload struct {
}

// A number that heard nothing for long was tried by itself.
type DeviceSelfTestPayload struct {
	// When, in Unix seconds
	At float64 `json:"at"`

	// What does not
	Error *string `json:"error"`

	// Whether it works
	Ok bool `json:"ok"`

	// Whether it got a new connection
	Reconnected bool `json:"reconnected"`

	// How long the test took
	TookMs float64 `json:"took_ms"`
}

// WhatsApp shut the number out for a while.
type DeviceTemporaryBanPayload struct {
	// The code WhatsApp gave
	Code float64 `json:"code"`

	// Until when
	ExpiresAt string `json:"expires_at"`

	// How long
	ExpiresInSeconds float64 `json:"expires_in_seconds"`

	// What it means
	Reason string `json:"reason"`
}

// A person answered, so the rest of a follow-up stays unsent. A reaction and a vote count as answers too.
type FollowUpAnsweredPayload struct {
	// The person
	ChatID string `json:"chat_id"`

	// The follow-up
	ID string `json:"id"`

	// How many messages WhatsApp had accepted by then
	Sent float64 `json:"sent"`
}

// A follow-up ended for a person without an answer.
type FollowUpEndedPayload struct {
	// The person
	ChatID string `json:"chat_id"`

	// The follow-up
	ID string `json:"id"`

	// How many messages WhatsApp accepted
	Sent float64 `json:"sent"`

	// `completed` after the last message, `failed` or `opted_out`
	Status string `json:"status"`
}

// Something about a group changed. Only that is told.
type GroupInfoPayload struct {
	// Whether only admins write
	Announce *bool `json:"announce,omitempty"`

	// Who did it
	ChangedBy *string `json:"changed_by,omitempty"`

	// What changed: `name`, `description`, `picture`, `locked`, `announce`, `join_approval`, `member_add_mode`, `ephemeral`, `invite_link`, `suspended` or `deleted`
	Changes []any `json:"changes"`

	// The group
	ChatID string `json:"chat_id"`

	// The new description
	Description *string `json:"description,omitempty"`

	// How long messages stay, in seconds
	DisappearingTimer *float64 `json:"disappearing_timer,omitempty"`

	// The new invitation. Nothing when the old one only ended
	InviteLink *string `json:"invite_link,omitempty"`

	// Whether an admin lets people in
	JoinApproval *bool `json:"join_approval,omitempty"`

	// Whether only admins change its details
	Locked *bool `json:"locked,omitempty"`

	// Who may add people
	MemberAddMode *string `json:"member_add_mode,omitempty"`

	// The new name
	Name *string `json:"name,omitempty"`

	// Who gave it
	NameSetBy *string `json:"name_set_by,omitempty"`

	// Why it was deleted
	Reason *string `json:"reason,omitempty"`

	// Yes when the picture is gone
	Removed *bool `json:"removed,omitempty"`

	// Whether WhatsApp closed the group
	Suspended *bool `json:"suspended,omitempty"`
}

// This number is in a group it was not in before.
type GroupJoinedPayload struct {
	// Who added it
	By *string `json:"by"`

	// The group
	ChatID string `json:"chat_id"`
}

// People came, left or have another role.
type GroupParticipantsPayload struct {
	// Who did it
	By *string `json:"by,omitempty"`

	// The group
	ChatID string `json:"chat_id"`

	// Who
	Jids []any `json:"jids"`

	// `join`, `leave`, `promote`, `demote`, `request` or `request_withdrawn`
	Type string `json:"type"`
}

// A part of the old messages could not be read or stored. The rest still comes in. The log says why.
type HistoryFailedPayload struct {
}

// The phone sent a part of the old messages.
type HistoryReceivedPayload struct {
	// How many chats
	Chats float64 `json:"chats"`

	// How many were older than you want
	LeftOut float64 `json:"left_out"`

	// How many messages
	Messages float64 `json:"messages"`

	// How far it is, in percent
	Progress *float64 `json:"progress"`
}

// A chat got a label or lost it.
type LabelAssociationPayload struct {
	// The chat
	ChatID string `json:"chat_id"`

	// The label
	LabelID string `json:"label_id"`

	// Whether it has it now
	Labeled bool `json:"labeled"`
}

// A label is new, changed or gone.
type LabelEditPayload struct {
	// The number of its colour
	Color *float64 `json:"color,omitempty"`

	// Yes when it is gone
	Deleted bool `json:"deleted"`

	// Whether it is in use
	IsActive *bool `json:"is_active,omitempty"`

	// Whether it cannot be changed
	IsImmutable *bool `json:"is_immutable,omitempty"`

	// The label
	LabelID string `json:"label_id"`

	// Until when it is silent
	MuteEndTimeMs *float64 `json:"mute_end_time_ms,omitempty"`

	// Its name
	Name *string `json:"name,omitempty"`

	// Its place
	OrderIndex *float64 `json:"order_index,omitempty"`

	// The id of a label WhatsApp made
	PredefinedID *string `json:"predefined_id,omitempty"`

	// What kind it is
	Type *string `json:"type,omitempty"`
}

// A message came in, or somebody wrote one on the phone of this number. With the fields of [who and where](#who-and-where).
type MessagePayload struct {
	// How many pictures and videos follow
	Album map[string]any `json:"album,omitempty"`

	// The message that opened the album
	AlbumID *string `json:"album_id,omitempty"`

	// The same for sound
	Audio *string `json:"audio,omitempty"`

	// The words: the text, or the caption of a file
	Body *string `json:"body"`

	// Text and buttons
	Buttons map[string]any `json:"buttons,omitempty"`

	// The chat: a person, a group, a channel, or `status@broadcast` for a status
	ChatID string `json:"chat_id"`

	// On an answer of Meta AI, which grows while it is written. No while more words follow, yes when it is whole
	Complete *bool `json:"complete,omitempty"`

	// A card with name, number and vCard
	Contact map[string]any `json:"contact,omitempty"`

	// Your own fields of this person, such as `city`
	ContactFields map[string]any `json:"contact_fields,omitempty"`

	// Several of them
	ContactsArray []any `json:"contacts_array,omitempty"`

	// The whole message the way `messages.get` gives it, whatever kind it is
	Content map[string]any `json:"content"`

	// The way into the chat
	Conversion map[string]any `json:"conversion,omitempty"`

	// The same for a document
	Document any `json:"document,omitempty"`

	// Seconds until it disappears
	Expiration *float64 `json:"expiration,omitempty"`

	// The file itself as `base64`, with `mime`, `name` and `size`, for a webhook with `embed_files_mb`. `error_code` and `error` instead when it could not be put in. In `message.sent` too
	File map[string]any `json:"file,omitempty"`

	// Whether it was forwarded
	Forwarded *bool `json:"forwarded,omitempty"`

	// How many times
	ForwardingScore *float64 `json:"forwarding_score,omitempty"`

	// Who wrote it. Empty when you did
	From string `json:"from"`

	// The hidden id of the same person
	FromLid *string `json:"from_lid,omitempty"`

	// The name they gave themselves
	FromName string `json:"from_name"`

	// Their WhatsApp username
	FromUsername *string `json:"from_username,omitempty"`

	// Yes when it stands in the status of the group, not in its chat
	GroupStatus *bool `json:"group_status,omitempty"`

	// The id of the message this event came with
	ID string `json:"id"`

	// Where to load the picture with your key. With a caption it is an object of `path` and `caption`
	Image any `json:"image,omitempty"`

	// The same, in the words GOWA uses
	InteractiveReply map[string]any `json:"interactive_reply,omitempty"`

	// Whether this number wrote it
	IsFromMe bool `json:"is_from_me"`

	// A menu
	List map[string]any `json:"list,omitempty"`

	// Where somebody is who shares it live
	LiveLocation map[string]any `json:"live_location,omitempty"`

	// Latitude, longitude, name and address
	Location map[string]any `json:"location,omitempty"`

	// Type, size, length and hash of the file
	MediaInfo map[string]any `json:"media_info,omitempty"`

	// The same as `mentions`, when there are any
	MentionedJids []any `json:"mentioned_jids,omitempty"`

	// Everybody named with an @
	Mentions []any `json:"mentions"`

	// Those of them with a hidden id
	MentionsLid []any `json:"mentions_lid"`

	// Yes when this number is named
	MentionsMe *bool `json:"mentions_me,omitempty"`

	// The picture this short video belongs to. A live or motion photo comes as two messages
	MotionOf *string `json:"motion_of,omitempty"`

	// Yes for the first message of a chat
	NewChat *bool `json:"new_chat,omitempty"`

	// An order with its total
	Order map[string]any `json:"order,omitempty"`

	// Question and answers
	Poll map[string]any `json:"poll,omitempty"`

	// A product of a catalog
	Product map[string]any `json:"product,omitempty"`

	// The words of that one
	QuotedBody *string `json:"quoted_body,omitempty"`

	// What kind of message that one is, such as `image`
	QuotedType *string `json:"quoted_type,omitempty"`

	// The message as WhatsApp sent it, for a webhook with `embed_raw`. The same JSON that `messages.raw` gives, and missing when that has nothing. `message.sent` has it for a message with a file
	Raw map[string]any `json:"raw,omitempty"`

	// The ad that led here, with `ctwa_clid`
	Referral map[string]any `json:"referral,omitempty"`

	// The message it answers
	RepliedToID *string `json:"replied_to_id"`

	// Who wrote that one
	RepliedToSender *string `json:"replied_to_sender,omitempty"`

	// Yes when it answers a status
	RepliedToStatus *bool `json:"replied_to_status,omitempty"`

	// What somebody picked from a menu or pressed
	Selection map[string]any `json:"selection,omitempty"`

	// The name from your contacts, else their own name, else the number
	SenderDisplayName string `json:"sender_display_name"`

	// The number of a post in a channel
	ServerID *float64 `json:"server_id,omitempty"`

	// `phone` when it was written on the phone of this number
	Source *string `json:"source,omitempty"`

	// The same for a sticker
	Sticker *string `json:"sticker,omitempty"`

	// When it was written
	Timestamp string `json:"timestamp"`

	// `text`, `image`, `video`, `voice`, `audio`, `document`, `sticker`, `location`, `contacts`, `poll`, `choice`, `order` and others
	Type string `json:"type"`

	// The same for a video
	Video any `json:"video,omitempty"`

	// The same for a round video
	VideoNote *string `json:"video_note,omitempty"`

	// Yes when it can be opened once
	ViewOnce *bool `json:"view_once,omitempty"`
}

// Somebody got, read or played your messages.
type MessageAckPayload struct {
	// When
	At string `json:"at"`

	// The chat
	ChatID string `json:"chat_id"`

	// Whose phone says so
	From string `json:"from"`

	// Their hidden id
	FromLid *string `json:"from_lid,omitempty"`

	// The messages
	Ids []any `json:"ids"`

	// Whether the chat is a group
	IsGroup bool `json:"is_group"`

	// `delivered`, `read` or `played`
	ReceiptType string `json:"receipt_type"`

	// The same in a sentence
	ReceiptTypeDescription string `json:"receipt_type_description"`

	// Their name
	SenderDisplayName string `json:"sender_display_name"`
}

// Somebody deleted a message on the phone of this number, only for themselves.
type MessageDeletedPayload struct {
	// The chat
	ChatID string `json:"chat_id"`

	// The deleted message
	DeletedMessageID string `json:"deleted_message_id"`

	// The same as `original_sender`
	From *string `json:"from"`

	// Its words
	OriginalContent *string `json:"original_content"`

	// Who wrote it
	OriginalSender *string `json:"original_sender"`

	// When it was written
	OriginalTimestamp string `json:"original_timestamp"`

	// Their name
	SenderDisplayName *string `json:"sender_display_name"`

	// When it was deleted
	Timestamp string `json:"timestamp"`

	// Whether this number wrote it
	WasFromMe bool `json:"was_from_me"`
}

// A message has new words. With the fields of [who and where](#who-and-where).
type MessageEditedPayload struct {
	// Its new words
	Body *string `json:"body"`

	// The chat: a person, a group, a channel, or `status@broadcast` for a status
	ChatID string `json:"chat_id"`

	// On an answer of Meta AI, which grows while it is written. No while more words follow, yes when it is whole
	Complete *bool `json:"complete,omitempty"`

	// Your own fields of this person, such as `city`
	ContactFields map[string]any `json:"contact_fields,omitempty"`

	// Its new content
	Content map[string]any `json:"content"`

	// Who wrote it. Empty when you did
	From string `json:"from"`

	// The hidden id of the same person
	FromLid *string `json:"from_lid,omitempty"`

	// The name they gave themselves
	FromName string `json:"from_name"`

	// Their WhatsApp username
	FromUsername *string `json:"from_username,omitempty"`

	// The id of the message this event came with
	ID string `json:"id"`

	// Whether this number wrote it
	IsFromMe bool `json:"is_from_me"`

	// No when WavePost never saw that message
	Known *bool `json:"known,omitempty"`

	// The message that changed
	OriginalMessageID string `json:"original_message_id"`

	// The name from your contacts, else their own name, else the number
	SenderDisplayName string `json:"sender_display_name"`

	// When it was written
	Timestamp string `json:"timestamp"`
}

// Somebody said whether they come to an event. With the fields of [who and where](#who-and-where).
type MessageEventAnswerPayload struct {
	// `going`, `not_going` or `maybe`, and nothing when it cannot be read
	Answer *string `json:"answer"`

	// The chat: a person, a group, a channel, or `status@broadcast` for a status
	ChatID string `json:"chat_id"`

	// Your own fields of this person, such as `city`
	ContactFields map[string]any `json:"contact_fields,omitempty"`

	// The event
	EventMessageID string `json:"event_message_id"`

	// Who wrote it. Empty when you did
	From string `json:"from"`

	// The hidden id of the same person
	FromLid *string `json:"from_lid,omitempty"`

	// The name they gave themselves
	FromName string `json:"from_name"`

	// Their WhatsApp username
	FromUsername *string `json:"from_username,omitempty"`

	// The id of the message this event came with
	ID string `json:"id"`

	// Whether this number wrote it
	IsFromMe bool `json:"is_from_me"`

	// Why the answer cannot be read
	Reason *string `json:"reason,omitempty"`

	// The name from your contacts, else their own name, else the number
	SenderDisplayName string `json:"sender_display_name"`

	// When it was written
	Timestamp string `json:"timestamp"`
}

// A message could not be sent and is not tried again.
type MessageFailedPayload struct {
	// Why, in words
	Error string `json:"error"`

	// The same as a code
	ErrorCode string `json:"error_code"`

	// The message
	ID string `json:"id"`
}

// A key that may not send alone wrote a message, and a person has to let it go. Webhooks and the log.
type MessageNeedsApprovalPayload struct {
	// Where it wants to go
	Chat string `json:"chat"`

	// The message
	ID string `json:"id"`

	// The name of the key
	Key string `json:"key"`

	// The kind of message
	Kind string `json:"kind"`

	// The words
	Text *string `json:"text"`
}

// Somebody pinned a message for everybody or took it down. With the fields of [who and where](#who-and-where).
type MessagePinnedPayload struct {
	// The chat: a person, a group, a channel, or `status@broadcast` for a status
	ChatID string `json:"chat_id"`

	// Your own fields of this person, such as `city`
	ContactFields map[string]any `json:"contact_fields,omitempty"`

	// Who wrote it. Empty when you did
	From string `json:"from"`

	// The hidden id of the same person
	FromLid *string `json:"from_lid,omitempty"`

	// The name they gave themselves
	FromName string `json:"from_name"`

	// Their WhatsApp username
	FromUsername *string `json:"from_username,omitempty"`

	// The id of the message this event came with
	ID string `json:"id"`

	// Whether this number wrote it
	IsFromMe bool `json:"is_from_me"`

	// No when it was taken down
	Pinned bool `json:"pinned"`

	// The message
	PinnedMessageID string `json:"pinned_message_id"`

	// The name from your contacts, else their own name, else the number
	SenderDisplayName string `json:"sender_display_name"`

	// When it was written
	Timestamp string `json:"timestamp"`
}

// Somebody voted in a poll or changed the vote. With the fields of [who and where](#who-and-where).
type MessagePollVotePayload struct {
	// The same in a sentence
	Body *string `json:"body,omitempty"`

	// The chat: a person, a group, a channel, or `status@broadcast` for a status
	ChatID string `json:"chat_id"`

	// Your own fields of this person, such as `city`
	ContactFields map[string]any `json:"contact_fields,omitempty"`

	// Who wrote it. Empty when you did
	From string `json:"from"`

	// The hidden id of the same person
	FromLid *string `json:"from_lid,omitempty"`

	// The name they gave themselves
	FromName string `json:"from_name"`

	// Their WhatsApp username
	FromUsername *string `json:"from_username,omitempty"`

	// The id of the message this event came with
	ID string `json:"id"`

	// Whether this number wrote it
	IsFromMe bool `json:"is_from_me"`

	// What they picked now. Nothing when the vote cannot be read
	Options []any `json:"options"`

	// The question with every answer
	Poll map[string]any `json:"poll,omitempty"`

	// The poll
	PollMessageID string `json:"poll_message_id"`

	// Why the vote cannot be read
	Reason *string `json:"reason,omitempty"`

	// The name from your contacts, else their own name, else the number
	SenderDisplayName string `json:"sender_display_name"`

	// When it was written
	Timestamp string `json:"timestamp"`
}

// Somebody put an emoji on a message or took it away. With the fields of [who and where](#who-and-where).
type MessageReactionPayload struct {
	// The chat: a person, a group, a channel, or `status@broadcast` for a status
	ChatID string `json:"chat_id"`

	// Your own fields of this person, such as `city`
	ContactFields map[string]any `json:"contact_fields,omitempty"`

	// Who wrote it. Empty when you did
	From string `json:"from"`

	// The hidden id of the same person
	FromLid *string `json:"from_lid,omitempty"`

	// The name they gave themselves
	FromName string `json:"from_name"`

	// Their WhatsApp username
	FromUsername *string `json:"from_username,omitempty"`

	// The id of the message this event came with
	ID string `json:"id"`

	// Whether this number wrote it
	IsFromMe bool `json:"is_from_me"`

	// The message
	ReactedMessageID string `json:"reacted_message_id"`

	// The emoji. Empty when it was taken away
	Reaction string `json:"reaction"`

	// The name from your contacts, else their own name, else the number
	SenderDisplayName string `json:"sender_display_name"`

	// When it was written
	Timestamp string `json:"timestamp"`
}

// An agent in Chatwoot wrote something that could not be sent. Webhooks and the log.
type MessageRefusedPayload struct {
	// The conversation in Chatwoot
	Conversation float64 `json:"conversation"`

	// Why, in words
	Error string `json:"error"`

	// The same as a code
	ErrorCode string `json:"error_code"`

	// The message there
	Message float64 `json:"message"`
}

// A message was deleted for everybody. With the fields of [who and where](#who-and-where).
type MessageRevokedPayload struct {
	// The chat: a person, a group, a channel, or `status@broadcast` for a status
	ChatID string `json:"chat_id"`

	// Your own fields of this person, such as `city`
	ContactFields map[string]any `json:"contact_fields,omitempty"`

	// Who wrote it. Empty when you did
	From string `json:"from"`

	// The hidden id of the same person
	FromLid *string `json:"from_lid,omitempty"`

	// The name they gave themselves
	FromName string `json:"from_name"`

	// Their WhatsApp username
	FromUsername *string `json:"from_username,omitempty"`

	// The id of the message this event came with
	ID string `json:"id"`

	// Whether this number wrote it
	IsFromMe bool `json:"is_from_me"`

	// Its chat
	RevokedChat string `json:"revoked_chat"`

	// Whether this number had written it
	RevokedFromMe bool `json:"revoked_from_me"`

	// The deleted message
	RevokedMessageID string `json:"revoked_message_id"`

	// The name from your contacts, else their own name, else the number
	SenderDisplayName string `json:"sender_display_name"`

	// When it was written
	Timestamp string `json:"timestamp"`
}

// A program or an agent sent a message, and WhatsApp took it. A webhook gets this one only when it asks for it by name. In webhooks and in the log, while the live stream has `message.state` too.
type MessageSentPayload struct {
	// The words
	Body *string `json:"body"`

	// Where it went
	ChatID string `json:"chat_id"`

	// The whole message
	Content map[string]any `json:"content"`

	// The id of the message
	ID string `json:"id"`

	// Always yes
	IsFromMe bool `json:"is_from_me"`

	// What you gave with it when you sent it
	Metadata map[string]any `json:"metadata"`

	// The message it answers
	RepliedToID *string `json:"replied_to_id"`

	// `api`, `chatwoot` and others
	Source string `json:"source"`

	// When it went out
	Timestamp string `json:"timestamp"`

	// The kind of message
	Type string `json:"type"`

	// The device that carried it, when an important message [went another way](keep-your-number.md)
	Via *string `json:"via,omitempty"`
}

// A message got a star or lost it, on the phone or here.
type MessageStarredPayload struct {
	// The chat
	ChatID string `json:"chat_id"`

	// The message
	ID string `json:"id"`

	// Whether it has one now
	Starred bool `json:"starred"`
}

// A message came that could not be opened. When the phone hands over its copy, `message` follows with the same `id`. With the fields of [who and where](#who-and-where).
type MessageUnreadablePayload struct {
	// The chat: a person, a group, a channel, or `status@broadcast` for a status
	ChatID string `json:"chat_id"`

	// Your own fields of this person, such as `city`
	ContactFields map[string]any `json:"contact_fields,omitempty"`

	// Who wrote it. Empty when you did
	From string `json:"from"`

	// The hidden id of the same person
	FromLid *string `json:"from_lid,omitempty"`

	// The name they gave themselves
	FromName string `json:"from_name"`

	// Their WhatsApp username
	FromUsername *string `json:"from_username,omitempty"`

	// The id of the message this event came with
	ID string `json:"id"`

	// Whether this number wrote it
	IsFromMe bool `json:"is_from_me"`

	// Why
	Reason string `json:"reason"`

	// The name from your contacts, else their own name, else the number
	SenderDisplayName string `json:"sender_display_name"`

	// When it was written
	Timestamp string `json:"timestamp"`
}

// Posts in a channel are new, or their reactions changed.
type NewsletterMessagePayload struct {
	// For each post `server_id`, `forwards_count` and `reaction_counts`. A poll has `votes` too: each `option` with its `count`, and `message_id` when the post is stored here
	Messages []any `json:"messages"`

	// The channel
	NewsletterID string `json:"newsletter_id"`
}

// Somebody you watch came online or left.
type PresencePayload struct {
	// Who
	From string `json:"from"`

	// Their hidden id
	FromLid *string `json:"from_lid,omitempty"`

	// When they were last here, if they show it
	LastSeen *string `json:"last_seen,omitempty"`

	// `available` or `unavailable`
	State string `json:"state"`
}

// BlastsCancel is what Blasts.Cancel takes.
type BlastsCancel struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the blast, from the answer to `blasts.create`.
	ID string `json:"id"`
}

// BlastsCreate is what Blasts.Create takes.
type BlastsCreate struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Leave out numbers that are not on WhatsApp instead of trying them.
	CheckNumbers *bool `json:"check_numbers,omitempty"`

	// Every text in it may hold places such as `{{name}}`. `{{phone}}` always works.
	Content Content `json:"content"`

	// A table with a header line. The column `phone` is needed, every other column fills the place of its name.
	Csv *string `json:"csv,omitempty"`

	// The follow-up that starts for each person who got the message. Its first wait begins then.
	FollowUp *string `json:"follow_up,omitempty"`

	// The pause between two people, 1 to 86400. 5 when left out. Some variation is added.
	IntervalSeconds *int64 `json:"interval_seconds,omitempty"`

	// Everyone in the chats with one of these labels, by id or name, beside the people named here. `{{name}}` is the name you know them by.
	Labels []string `json:"labels,omitempty"`

	// What you call the blast in lists.
	Name string `json:"name"`

	// The people, or use `csv`.
	Recipients []Person `json:"recipients,omitempty"`

	// Or a tab of a Google Sheet that is connected with a webhook. It is read once, now.
	Sheet *SheetTab `json:"sheet,omitempty"`

	// Ids of earlier blasts. Whoever got one of them, or is still in its line, is left out of this one.
	SkipBlasts []string `json:"skip_blasts,omitempty"`

	// Unix time in seconds. Starts now when left out.
	StartsAt *int64 `json:"starts_at,omitempty"`
}

// BlastsGet is what Blasts.Get takes.
type BlastsGet struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the blast, from the answer to `blasts.create`.
	ID string `json:"id"`
}

// BlastsList is what Blasts.List takes.
type BlastsList struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Only blasts in this state.
	Status *string `json:"status,omitempty"`
}

// BlastsPause is what Blasts.Pause takes.
type BlastsPause struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the blast, from the answer to `blasts.create`.
	ID string `json:"id"`
}

// BlastsPreview is what Blasts.Preview takes.
type BlastsPreview struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Leave out numbers that are not on WhatsApp instead of trying them.
	CheckNumbers *bool `json:"check_numbers,omitempty"`

	// Every text in it may hold places such as `{{name}}`. `{{phone}}` always works.
	Content Content `json:"content"`

	// A table with a header line. The column `phone` is needed, every other column fills the place of its name.
	Csv *string `json:"csv,omitempty"`

	// The follow-up that starts for each person who got the message. Its first wait begins then.
	FollowUp *string `json:"follow_up,omitempty"`

	// The pause between two people, 1 to 86400. 5 when left out. Some variation is added.
	IntervalSeconds *int64 `json:"interval_seconds,omitempty"`

	// Everyone in the chats with one of these labels, by id or name, beside the people named here. `{{name}}` is the name you know them by.
	Labels []string `json:"labels,omitempty"`

	// What you call the blast in lists.
	Name string `json:"name"`

	// The people, or use `csv`.
	Recipients []Person `json:"recipients,omitempty"`

	// Or a tab of a Google Sheet that is connected with a webhook. It is read once, now.
	Sheet *SheetTab `json:"sheet,omitempty"`

	// Ids of earlier blasts. Whoever got one of them, or is still in its line, is left out of this one.
	SkipBlasts []string `json:"skip_blasts,omitempty"`

	// Unix time in seconds. Starts now when left out.
	StartsAt *int64 `json:"starts_at,omitempty"`
}

// BlastsRecipients is what Blasts.Recipients takes.
type BlastsRecipients struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the blast, from the answer to `blasts.create`.
	ID string `json:"id"`

	// Continue after the `n` of the last one you have.
	After *int64 `json:"after,omitempty"`

	// 1 to 1000, 100 when left out.
	Limit *int64 `json:"limit,omitempty"`

	// Only people whose message is in this state.
	Status *string `json:"status,omitempty"`
}

// BlastsResume is what Blasts.Resume takes.
type BlastsResume struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the blast, from the answer to `blasts.create`.
	ID string `json:"id"`
}

// BlastsRetry is what Blasts.Retry takes.
type BlastsRetry struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the blast, from the answer to `blasts.create`.
	ID string `json:"id"`
}

// BotsConversation is what Bots.Conversation takes.
type BotsConversation struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Who gets a message: a phone number with country code, a username such as `@demo`, or the address of a group or channel.
	Chat string `json:"chat"`
}

// BotsConversations is what Bots.Conversations takes.
type BotsConversations struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Only the chats of this bot.
	Bot *string `json:"bot,omitempty"`

	// Only this chat. The answer is empty when no bot was there.
	Chat *string `json:"chat,omitempty"`

	// 1 to 500, 100 when left out. The latest come first.
	Limit *int64 `json:"limit,omitempty"`

	// `true` gives the chats that wait for a person, `false` those where a bot talks.
	Paused *bool `json:"paused,omitempty"`
}

// BotsCreate is what Bots.Create takes.
type BotsCreate struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Where the bot answers: `direct` for chats with one person, `groups` or `everywhere`.
	Chats *Where `json:"chats,omitempty"`

	Choices *Choices `json:"choices,omitempty"`

	// Wait until the person wrote nothing for so many seconds, and give the bot everything at once. At most 60.
	CollectSeconds *int64 `json:"collect_seconds,omitempty"`

	// Words in an answer of the bot that end the conversation, such as `#end`. The person does not see them.
	EndMark *string `json:"end_mark,omitempty"`

	// A conversation ends when nobody wrote for so many minutes. 1440 when left out, 0 means never.
	EndsAfterMinutes *int64 `json:"ends_after_minutes,omitempty"`

	// Never these people and groups.
	Except []Address `json:"except,omitempty"`

	// Where the bot's program reaches this gateway, such as `https://whatsapp.example.com`. With it the bot gets links to the files people send. They work for a day and need no key.
	GatewayURL *string `json:"gateway_url,omitempty"`

	// Sent when a conversation ends by a word or by silence.
	Goodbye *string `json:"goodbye,omitempty"`

	Hours *Hours `json:"hours,omitempty"`

	Listen *Listen `json:"listen,omitempty"`

	// `contains` one of the words, is `exact` one of them, `starts_with` one, or fits a `pattern`, a regular expression.
	Match *Match `json:"match,omitempty"`

	// More answers than this to one chat within an hour look like two robots that talk to each other, and the bot goes quiet there for an hour. 100 when left out, 0 means no limit.
	MostAnswersPerHour *int64 `json:"most_answers_per_hour,omitempty"`

	// What you call the bot in lists. Customers do not see it.
	Name *string `json:"name,omitempty"`

	Nudge *Nudge `json:"nudge,omitempty"`

	// Sent when the bot cannot answer.
	OnFailure *string `json:"on_failure,omitempty"`

	// Only these people and groups.
	Only []Address `json:"only,omitempty"`

	// In a group, answer only when somebody mentions this number or replies to it.
	OnlyWhenNamed *bool `json:"only_when_named,omitempty"`

	// Stay silent where your side wrote the first message of the last 24 hours.
	OnlyWhenTheyStart *bool `json:"only_when_they_start,omitempty"`

	// When your side writes exactly one of these in a chat, the bot is quiet there until it is resumed.
	PauseWords []string `json:"pause_words,omitempty"`

	// The bot stays and answers nobody.
	Paused *bool `json:"paused,omitempty"`

	// Words in an answer of the bot that call a person, such as `#person`. The person does not see them.
	PersonMark *string `json:"person_mark,omitempty"`

	// Whoever writes exactly one of these gets a person. The bot is quiet from then on.
	PersonWords []string `json:"person_words,omitempty"`

	// So long the bot is quiet in a chat after a person of your side wrote there or was called. 60 when left out, 0 means it goes on at once, -1 means until it is resumed.
	QuietMinutesAfterPerson *int64 `json:"quiet_minutes_after_person,omitempty"`

	// Give emoji reactions to the bot too.
	Reactions *bool `json:"reactions,omitempty"`

	// A new conversation starts no sooner than so many minutes after the last one ended.
	RestartAfterMinutes *int64 `json:"restart_after_minutes,omitempty"`

	// When your side writes exactly one of these in a chat, the bot answers there again.
	ResumeWords []string `json:"resume_words,omitempty"`

	// The program that answers.
	Service *Service `json:"service,omitempty"`

	// Every paragraph becomes its own message.
	Split *bool `json:"split,omitempty"`

	// Whoever writes exactly one of these ends the conversation.
	StopWords []string `json:"stop_words,omitempty"`

	// Show "typing" while the bot thinks.
	Typing *bool `json:"typing,omitempty"`

	// Show "typing" for so many seconds before each message of the answer. At most 30.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// Your own values for the bot, next to what it knows about the person.
	Variables map[string]any `json:"variables,omitempty"`

	// Words that start it. Empty means every message. Bots with words come before bots without.
	Words []string `json:"words,omitempty"`
}

// BotsDelete is what Bots.Delete takes.
type BotsDelete struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the bot, from `bots.list`.
	ID string `json:"id"`
}

// BotsEnd is what Bots.End takes.
type BotsEnd struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Who gets a message: a phone number with country code, a username such as `@demo`, or the address of a group or channel.
	Chat string `json:"chat"`
}

// BotsGet is what Bots.Get takes.
type BotsGet struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the bot, from `bots.list`.
	ID string `json:"id"`
}

// BotsList is what Bots.List takes.
type BotsList struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`
}

// BotsModels is what Bots.Models takes.
type BotsModels struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Use the saved key of this bot, when you leave the key out.
	Bot *string `json:"bot,omitempty"`

	// A service of the type `openai`. Its `model` may be left out.
	Service Service `json:"service"`
}

// BotsPause is what Bots.Pause takes.
type BotsPause struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Who gets a message: a phone number with country code, a username such as `@demo`, or the address of a group or channel.
	Chat string `json:"chat"`

	// How long. Until somebody resumes it when left out.
	Minutes *int64 `json:"minutes,omitempty"`
}

// BotsResume is what Bots.Resume takes.
type BotsResume struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Who gets a message: a phone number with country code, a username such as `@demo`, or the address of a group or channel.
	Chat string `json:"chat"`
}

// BotsStart is what Bots.Start takes.
type BotsStart struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the bot, from `bots.list`.
	ID string `json:"id"`

	// Who gets a message: a phone number with country code, a username such as `@demo`, or the address of a group or channel.
	Chat string `json:"chat"`

	// What the bot answers first, as if the person had written it. A flow that greets by itself needs none.
	Text *string `json:"text,omitempty"`

	// Your own values for this conversation, such as an order number.
	Variables map[string]any `json:"variables,omitempty"`
}

// BotsTest is what Bots.Test takes.
type BotsTest struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the bot, from `bots.list`.
	ID string `json:"id"`

	// Ask also when the bot would leave this message alone because of its words or its hours.
	Anyway *bool `json:"anyway,omitempty"`

	// Fields of the bot to try with other values, without saving them. The bot that answers people stays as it is.
	Changes *BotsTestChanges `json:"changes,omitempty"`

	// From the answer before, to go on with that conversation.
	Conversation *string `json:"conversation,omitempty"`

	// What the person writes.
	Text string `json:"text"`

	// Your own values for this conversation.
	Variables map[string]any `json:"variables,omitempty"`
}

// Fields of the bot to try with other values, without saving them. The bot that answers people stays as it is.
type BotsTestChanges struct {
	// One of direct, groups, everywhere.
	Chats *string `json:"chats,omitempty"`

	// How the answers to pick from look in the chat. One of list, poll, numbers, buttons.
	Choices *string `json:"choices,omitempty"`

	// Wait until the person wrote nothing for so many seconds, and give the bot everything at once. At most 60.
	CollectSeconds *int64 `json:"collect_seconds,omitempty"`

	// Words in an answer of the bot that end the conversation, such as `#end`. The person does not see them.
	EndMark *string `json:"end_mark,omitempty"`

	// A conversation ends when nobody wrote for so many minutes. 1440 when left out, 0 means never.
	EndsAfterMinutes *int64 `json:"ends_after_minutes,omitempty"`

	// Never these people and groups.
	Except []string `json:"except,omitempty"`

	// Where the bot's program reaches this gateway, such as `https://whatsapp.example.com`. With it the bot gets links to the files people send. They work for a day and need no key.
	GatewayURL *string `json:"gateway_url,omitempty"`

	// Sent when a conversation ends by a word or by silence.
	Goodbye *string `json:"goodbye,omitempty"`

	// Opening hours on the clock of a place.
	Hours *BotsTestChangesHours `json:"hours,omitempty"`

	// Turns voice messages into text before the bot gets them.
	Listen *BotsTestChangesListen `json:"listen,omitempty"`

	// One of starts_with, contains, exact, pattern.
	Match *string `json:"match,omitempty"`

	// More answers than this to one chat within an hour look like two robots that talk to each other, and the bot goes quiet there for an hour. 100 when left out, 0 means no limit.
	MostAnswersPerHour *int64 `json:"most_answers_per_hour,omitempty"`

	Name *string `json:"name,omitempty"`

	// What happens when the person does not answer.
	Nudge *BotsTestChangesNudge `json:"nudge,omitempty"`

	// Sent when the bot cannot answer.
	OnFailure *string `json:"on_failure,omitempty"`

	// Only these people and groups.
	Only []string `json:"only,omitempty"`

	// In a group, answer only when somebody mentions this number or replies to it.
	OnlyWhenNamed *bool `json:"only_when_named,omitempty"`

	// Stay silent where your side wrote the first message of the last 24 hours.
	OnlyWhenTheyStart *bool `json:"only_when_they_start,omitempty"`

	// When your side writes exactly one of these in a chat, the bot is quiet there until it is resumed.
	PauseWords []string `json:"pause_words,omitempty"`

	Paused *bool `json:"paused,omitempty"`

	// Words in an answer of the bot that call a person, such as `#person`. The person does not see them.
	PersonMark *string `json:"person_mark,omitempty"`

	// Whoever writes exactly one of these gets a person. The bot is quiet from then on.
	PersonWords []string `json:"person_words,omitempty"`

	// So long the bot is quiet in a chat after a person of your side wrote there or was called. 60 when left out, 0 means it goes on at once, -1 means until it is resumed.
	QuietMinutesAfterPerson *int64 `json:"quiet_minutes_after_person,omitempty"`

	// Give emoji reactions to the bot too.
	Reactions *bool `json:"reactions,omitempty"`

	// A new conversation starts no sooner than so many minutes after the last one ended.
	RestartAfterMinutes *int64 `json:"restart_after_minutes,omitempty"`

	// When your side writes exactly one of these in a chat, the bot answers there again.
	ResumeWords []string `json:"resume_words,omitempty"`

	// The program that answers.
	Service *BotsTestChangesService `json:"service,omitempty"`

	// Every paragraph becomes its own message.
	Split *bool `json:"split,omitempty"`

	// Whoever writes exactly one of these ends the conversation.
	StopWords []string `json:"stop_words,omitempty"`

	// Show "typing" while the bot thinks.
	Typing *bool `json:"typing,omitempty"`

	// Show "typing" for so many seconds before each message of the answer. At most 30.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// Your own values for the bot, next to what it knows about the person.
	Variables map[string]any `json:"variables,omitempty"`

	// Words that start it. Empty means every message. Bots with words come before bots without.
	Words []string `json:"words,omitempty"`
}

// Opening hours on the clock of a place.
type BotsTestChangesHours struct {
	// 0 or 7 is Sunday, 6 is Saturday. Every day when left out.
	Days []int64 `json:"days,omitempty"`

	// Such as `09:00`.
	From string `json:"from"`

	// Turns it around: every time but these hours. For an away message.
	Outside *bool `json:"outside,omitempty"`

	// Such as `Europe/London`.
	Timezone string `json:"timezone"`

	// Such as `17:00`. Earlier than `from` means the next morning.
	Until string `json:"until"`
}

// Turns voice messages into text before the bot gets them.
type BotsTestChangesListen struct {
	// Never shown again. Left out, the key of the bot counts when both are the same server.
	Key *string `json:"key,omitempty"`

	// Such as `id`. Found by itself when left out.
	Language *string `json:"language,omitempty"`

	// `whisper-1` when left out.
	Model *string `json:"model,omitempty"`

	// A server with `/audio/transcriptions`, such as OpenAI, Groq or your own Whisper. `https://api.openai.com/v1` when left out.
	URL *string `json:"url,omitempty"`
}

// What happens when the person does not answer.
type BotsTestChangesNudge struct {
	AfterMinutes *int64 `json:"after_minutes,omitempty"`

	// Given to the bot as if the person had written it, so that a flow goes on.
	TellBot *string `json:"tell_bot,omitempty"`

	// Sent to the person.
	Text *string `json:"text,omitempty"`
}

type BotsTestChangesService struct {
	// One of practice, http, n8n, typebot, dify, flowise, openai, langflow, a2a, dialogflow, voiceflow, botpress, rasa, direct_line.
	Type string `json:"type"`

	Headers map[string]string `json:"headers,omitempty"`

	Key *string `json:"key,omitempty"`

	URL *string `json:"url,omitempty"`

	// For basic authentication.
	User *string `json:"user,omitempty"`

	// The public name of the flow: the last part of its address.
	Typebot *string `json:"typebot,omitempty"`

	// One of workflow, completion, chat.
	App *string `json:"app,omitempty"`

	// The input of a workflow or completion app that takes the message. `query` when left out.
	Input *string `json:"input,omitempty"`

	// The output of a workflow that holds the answer. Its first text when left out.
	Output *string `json:"output,omitempty"`

	// One of chat, responses.
	API *string `json:"api,omitempty"`

	// Who the bot is and what it knows. Places such as `{{name}}` are filled in.
	Instructions *string `json:"instructions,omitempty"`

	// Let the bot hand the chat to a person by itself.
	MayCallPerson *bool `json:"may_call_person,omitempty"`

	Model *string `json:"model,omitempty"`

	// Sent along with each request, such as `{"temperature": 0.3}` or a saved `prompt`.
	More map[string]any `json:"more,omitempty"`

	// How many earlier messages of the conversation it reads each time. 20 when left out.
	Remember *int64 `json:"remember,omitempty"`

	// What the bot may ask your programs while it thinks of an answer.
	Tools []Tool `json:"tools,omitempty"`

	// For CX: `projects/…/locations/…/agents/…`. Leave it out for ES.
	Agent *string `json:"agent,omitempty"`

	// Such as `en` or `id`. `en` when left out.
	Language *string `json:"language,omitempty"`

	// `production` when left out.
	Version *string `json:"version,omitempty"`
}

// BotsUpdate is what Bots.Update takes.
type BotsUpdate struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	ID string `json:"id"`

	// Where the bot answers: `direct` for chats with one person, `groups` or `everywhere`. One of direct, groups, everywhere.
	Chats *string `json:"chats,omitempty"`

	// How the answers to pick from look in the chat. One of list, poll, numbers, buttons.
	Choices *string `json:"choices,omitempty"`

	// Wait until the person wrote nothing for so many seconds, and give the bot everything at once. At most 60.
	CollectSeconds *int64 `json:"collect_seconds,omitempty"`

	// Words in an answer of the bot that end the conversation, such as `#end`. The person does not see them.
	EndMark *string `json:"end_mark,omitempty"`

	// A conversation ends when nobody wrote for so many minutes. 1440 when left out, 0 means never.
	EndsAfterMinutes *int64 `json:"ends_after_minutes,omitempty"`

	// Never these people and groups.
	Except []string `json:"except,omitempty"`

	// Where the bot's program reaches this gateway, such as `https://whatsapp.example.com`. With it the bot gets links to the files people send. They work for a day and need no key.
	GatewayURL *string `json:"gateway_url,omitempty"`

	// Sent when a conversation ends by a word or by silence.
	Goodbye *string `json:"goodbye,omitempty"`

	// Opening hours on the clock of a place.
	Hours *BotsTestChangesHours `json:"hours,omitempty"`

	// Turns voice messages into text before the bot gets them.
	Listen *BotsTestChangesListen `json:"listen,omitempty"`

	// `contains` one of the words, is `exact` one of them, `starts_with` one, or fits a `pattern`, a regular expression. One of starts_with, contains, exact, pattern.
	Match *string `json:"match,omitempty"`

	// More answers than this to one chat within an hour look like two robots that talk to each other, and the bot goes quiet there for an hour. 100 when left out, 0 means no limit.
	MostAnswersPerHour *int64 `json:"most_answers_per_hour,omitempty"`

	// What you call the bot in lists. Customers do not see it.
	Name *string `json:"name,omitempty"`

	// What happens when the person does not answer.
	Nudge *BotsTestChangesNudge `json:"nudge,omitempty"`

	// Sent when the bot cannot answer.
	OnFailure *string `json:"on_failure,omitempty"`

	// Only these people and groups.
	Only []string `json:"only,omitempty"`

	// In a group, answer only when somebody mentions this number or replies to it.
	OnlyWhenNamed *bool `json:"only_when_named,omitempty"`

	// Stay silent where your side wrote the first message of the last 24 hours.
	OnlyWhenTheyStart *bool `json:"only_when_they_start,omitempty"`

	// When your side writes exactly one of these in a chat, the bot is quiet there until it is resumed.
	PauseWords []string `json:"pause_words,omitempty"`

	// The bot stays and answers nobody.
	Paused *bool `json:"paused,omitempty"`

	// Words in an answer of the bot that call a person, such as `#person`. The person does not see them.
	PersonMark *string `json:"person_mark,omitempty"`

	// Whoever writes exactly one of these gets a person. The bot is quiet from then on.
	PersonWords []string `json:"person_words,omitempty"`

	// So long the bot is quiet in a chat after a person of your side wrote there or was called. 60 when left out, 0 means it goes on at once, -1 means until it is resumed.
	QuietMinutesAfterPerson *int64 `json:"quiet_minutes_after_person,omitempty"`

	// Give emoji reactions to the bot too.
	Reactions *bool `json:"reactions,omitempty"`

	// A new conversation starts no sooner than so many minutes after the last one ended.
	RestartAfterMinutes *int64 `json:"restart_after_minutes,omitempty"`

	// When your side writes exactly one of these in a chat, the bot answers there again.
	ResumeWords []string `json:"resume_words,omitempty"`

	// The program that answers.
	Service *BotsTestChangesService `json:"service,omitempty"`

	// Every paragraph becomes its own message.
	Split *bool `json:"split,omitempty"`

	// Whoever writes exactly one of these ends the conversation.
	StopWords []string `json:"stop_words,omitempty"`

	// Show "typing" while the bot thinks.
	Typing *bool `json:"typing,omitempty"`

	// Show "typing" for so many seconds before each message of the answer. At most 30.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// Your own values for the bot, next to what it knows about the person.
	Variables map[string]any `json:"variables,omitempty"`

	// Words that start it. Empty means every message. Bots with words come before bots without.
	Words []string `json:"words,omitempty"`
}

// BusinessAddCollection2 is what Business.AddCollection takes.
type BusinessAddCollection2 struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// At most 30 characters.
	Name string `json:"name"`

	// The ids of the products.
	Products []string `json:"products"`
}

// BusinessAddProduct2 is what Business.AddProduct takes.
type BusinessAddProduct2 struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The number your business uses for it. No two products share one.
	Code *string `json:"code,omitempty"`

	// Three letters, such as `USD`. Needed with a price.
	Currency *string `json:"currency,omitempty"`

	// The words under the product.
	Description *string `json:"description,omitempty"`

	// Keep it in the catalog without showing it to anybody.
	Hidden *bool `json:"hidden,omitempty"`

	// The name of the product, as customers see it.
	Name string `json:"name"`

	// 1 to 10 pictures, the first one is the cover. WhatsApp takes no product without a picture.
	Pictures []Media `json:"pictures"`

	// Such as `12.5`. A product may go without a price.
	Price *float64 `json:"price,omitempty"`

	// The lower price, in the same units as `price`.
	SalePrice *float64 `json:"sale_price,omitempty"`

	// Page of the product in your shop.
	URL *string `json:"url,omitempty"`
}

// BusinessChange2 is what Business.Change takes.
type BusinessChange2 struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The street and town of the business.
	Address *string `json:"address,omitempty"`

	// Whether people can put products in a cart and order them.
	Cart *bool `json:"cart,omitempty"`

	// The ids of what kind of business this is, as in `business.get`.
	Categories []string `json:"categories,omitempty"`

	// What the business does, as its profile shows it.
	Description *string `json:"description,omitempty"`

	// The mail address customers see.
	Email *string `json:"email,omitempty"`

	// When the business is open. An empty list takes the hours away.
	Hours []NewOpening `json:"hours,omitempty"`

	// A line below the hours, such as "Closed on holidays".
	HoursNote *string `json:"hours_note,omitempty"`

	// Degrees north, below zero for south.
	Latitude *float64 `json:"latitude,omitempty"`

	// Degrees east, below zero for west.
	Longitude *float64 `json:"longitude,omitempty"`

	// The time zone of the hours, such as `Europe/London`.
	Timezone *string `json:"timezone,omitempty"`

	// The pages of the business.
	Websites []string `json:"websites,omitempty"`
}

// BusinessChangeCollection is what Business.ChangeCollection takes.
type BusinessChangeCollection struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the collection, from `business.collections`.
	Collection string `json:"collection"`

	// Ids of products to put in.
	Add []string `json:"add,omitempty"`

	// The name of the collection, as customers see it.
	Name *string `json:"name,omitempty"`

	// Ids of products to take out.
	Remove []string `json:"remove,omitempty"`
}

// BusinessChangeProduct is what Business.ChangeProduct takes.
type BusinessChangeProduct struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the product, from `business.products`.
	Product string `json:"product"`

	// Your own number for the product. Customers can see it.
	Code *string `json:"code,omitempty"`

	// Three letters, such as `USD` or `EUR`.
	Currency *string `json:"currency,omitempty"`

	// An empty text takes it away. The same goes for `url` and `code`.
	Description *string `json:"description,omitempty"`

	// The product stays and customers do not see it.
	Hidden *bool `json:"hidden,omitempty"`

	// The new name of the product.
	Name *string `json:"name,omitempty"`

	// Takes the place of all present pictures.
	Pictures []Media `json:"pictures,omitempty"`

	// 0 takes the price away.
	Price *float64 `json:"price,omitempty"`

	// 0 ends the sale.
	SalePrice *float64 `json:"sale_price,omitempty"`

	// A page about the product.
	URL *string `json:"url,omitempty"`
}

// BusinessCollections is what Business.Collections takes.
type BusinessCollections struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Business string `json:"business"`

	// Where the next page begins, from the answer before.
	After *string `json:"after,omitempty"`

	// 1 to 100, 20 when left out.
	Limit *int64 `json:"limit,omitempty"`

	// How many products of each collection, 1 to 500. 50 when left out.
	ProductsLimit *int64 `json:"products_limit,omitempty"`
}

// BusinessDeleteCollection is what Business.DeleteCollection takes.
type BusinessDeleteCollection struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the collection, from `business.collections`.
	Collection string `json:"collection"`
}

// BusinessDeleteProduct is what Business.DeleteProduct takes.
type BusinessDeleteProduct struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the product, from `business.products`.
	Product string `json:"product"`
}

// BusinessGet is what Business.Get takes.
type BusinessGet struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Business string `json:"business"`
}

// BusinessOrder is what Business.Order takes.
type BusinessOrder struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Business string `json:"business"`

	// The id of the order, from the message with it.
	Order string `json:"order"`

	// The token of the order, from the same message.
	Token string `json:"token"`
}

// BusinessProducts is what Business.Products takes.
type BusinessProducts struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Business string `json:"business"`

	// `next` of the previous page.
	After *string `json:"after,omitempty"`

	// 1 to 100, 20 when left out.
	Limit *int64 `json:"limit,omitempty"`
}

// BusinessRemoveCover is what Business.RemoveCover takes.
type BusinessRemoveCover struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id that WhatsApp gave the photo.
	Photo string `json:"photo"`
}

// CallsAnswer is what Calls.Answer takes.
type CallsAnswer struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the call, from the event `call` or from `calls.start`.
	Call string `json:"call"`

	// Hang up when the file is over.
	HangUpAfter *bool `json:"hang_up_after,omitempty"`

	// A sound file to play, at most 10 minutes.
	Play *CallsAnswerPlay `json:"play,omitempty"`

	// Record both sides. Set it only when everyone on the call agreed.
	RecordWithConsent *bool `json:"record_with_consent,omitempty"`

	// Words to speak instead of a file. They need a speech server in the settings.
	Say *string `json:"say,omitempty"`

	// What the other side hears from the first second. One of silence, tone, client.
	Sound *string `json:"sound,omitempty"`

	// Pictures need a client on both sockets, so `sound` must be `client`.
	Video *bool `json:"video,omitempty"`

	// The voice for `say`, one of `speech.voices`.
	Voice *string `json:"voice,omitempty"`
}

// A sound file to play, at most 10 minutes.
type CallsAnswerPlay struct {
	Base64 *string `json:"base64,omitempty"`

	ID *string `json:"id,omitempty"`

	// Found from the file itself when left out.
	Mime *string `json:"mime,omitempty"`

	// The file name people see.
	Name *string `json:"name,omitempty"`

	URL *string `json:"url,omitempty"`
}

// CallsCurrent is what Calls.Current takes.
type CallsCurrent struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`
}

// CallsDeleteRecording is what Calls.DeleteRecording takes.
type CallsDeleteRecording struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the call, from the event `call` or from `calls.start`.
	Call string `json:"call"`
}

// CallsGet is what Calls.Get takes.
type CallsGet struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the call, from the event `call` or from `calls.start`.
	Call string `json:"call"`
}

// CallsHangUp is what Calls.HangUp takes.
type CallsHangUp struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the call, from the event `call` or from `calls.start`.
	Call string `json:"call"`
}

// CallsLink is what Calls.Link takes.
type CallsLink struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A link for calls with pictures.
	Video *bool `json:"video,omitempty"`
}

// CallsList is what Calls.List takes.
type CallsList struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Only calls from this person or in this group.
	Chat *string `json:"chat,omitempty"`

	// Only calls that came in, or only those that went out. One of incoming, outgoing.
	Direction *string `json:"direction,omitempty"`

	// 1 to 500, 50 when left out.
	Limit *int64 `json:"limit,omitempty"`

	// How many to leave out from the beginning, for the next page.
	Offset *int64 `json:"offset,omitempty"`
}

// CallsMute is what Calls.Mute takes.
type CallsMute struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the call, from the event `call` or from `calls.start`.
	Call string `json:"call"`

	// Whether the other side hears nothing from here.
	Muted bool `json:"muted"`
}

// CallsPlay is what Calls.Play takes.
type CallsPlay struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the call, from the event `call` or from `calls.start`.
	Call string `json:"call"`

	// At most 10 minutes. It plays instead of the microphone. Give this or `say`.
	File *CallsPlayFile `json:"file,omitempty"`

	// Hang up when the file is over.
	HangUpAfter *bool `json:"hang_up_after,omitempty"`

	// Words to speak instead of a file. They need a speech server in the settings.
	Say *string `json:"say,omitempty"`

	// The voice for `say`, one of `speech.voices`.
	Voice *string `json:"voice,omitempty"`
}

// At most 10 minutes. It plays instead of the microphone. Give this or `say`.
type CallsPlayFile struct {
	Base64 *string `json:"base64,omitempty"`

	ID *string `json:"id,omitempty"`

	// Found from the file itself when left out.
	Mime *string `json:"mime,omitempty"`

	// The file name people see.
	Name *string `json:"name,omitempty"`

	URL *string `json:"url,omitempty"`
}

// CallsRecord is what Calls.Record takes.
type CallsRecord struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the call, from the event `call` or from `calls.start`.
	Call string `json:"call"`

	// True when everyone on the call agreed to the recording.
	Consent bool `json:"consent"`
}

// CallsRecording is what Calls.Recording takes.
type CallsRecording struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the call, from the event `call` or from `calls.start`.
	Call string `json:"call"`
}

// CallsReject is what Calls.Reject takes.
type CallsReject struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the call, from the event `call` or from `calls.start`.
	Call string `json:"call"`
}

// CallsStart is what Calls.Start takes.
type CallsStart struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Hang up when the file is over.
	HangUpAfter *bool `json:"hang_up_after,omitempty"`

	// A sound file that plays once the call is answered, at most 10 minutes.
	Play *Media `json:"play,omitempty"`

	// Record both sides from the answer on. Set it only when everyone on the call agreed.
	RecordWithConsent *bool `json:"record_with_consent,omitempty"`

	// Words to speak once the call is answered, instead of a file. They need a speech server in the settings.
	Say *string `json:"say,omitempty"`

	Sound *Sound `json:"sound,omitempty"`

	To Address `json:"to"`

	// Pictures need a client on both sockets, so `sound` must be `client`.
	Video *bool `json:"video,omitempty"`

	// The voice for `say`, one of `speech.voices`.
	Voice *string `json:"voice,omitempty"`
}

// CallsStopPlaying is what Calls.StopPlaying takes.
type CallsStopPlaying struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the call, from the event `call` or from `calls.start`.
	Call string `json:"call"`
}

// CallsStopRecording is what Calls.StopRecording takes.
type CallsStopRecording struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the call, from the event `call` or from `calls.start`.
	Call string `json:"call"`
}

// CallsWords is what Calls.Words takes.
type CallsWords struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the call, from the event `call` or from `calls.start`.
	Call string `json:"call"`

	// The language that is spoken, such as `id`. Found by itself when left out.
	Language *string `json:"language,omitempty"`
}

// ChannelsAdmins is what Channels.Admins takes.
type ChannelsAdmins struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Channel string `json:"channel"`
}

// ChannelsBecomeAdmin is what Channels.BecomeAdmin takes.
type ChannelsBecomeAdmin struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Channel string `json:"channel"`
}

// ChannelsCounts is what Channels.Counts takes.
type ChannelsCounts struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Channel string `json:"channel"`

	// Only messages after this `server_id`.
	After int64 `json:"after"`

	// 1 to 100, 50 when left out.
	Limit *int64 `json:"limit,omitempty"`

	// Only changes since this time, in Unix seconds.
	Since *int64 `json:"since,omitempty"`
}

// ChannelsCreate is what Channels.Create takes.
type ChannelsCreate struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// What the channel is about.
	Description *string `json:"description,omitempty"`

	// The name of the channel.
	Name string `json:"name"`
}

// ChannelsDelete is what Channels.Delete takes.
type ChannelsDelete struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Channel string `json:"channel"`
}

// ChannelsDemote is what Channels.Demote takes.
type ChannelsDemote struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Channel string `json:"channel"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	User string `json:"user"`
}

// ChannelsDirectory is what Channels.Directory takes.
type ChannelsDirectory struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// `next` of the previous page.
	After *string `json:"after,omitempty"`

	// Only channels about these things.
	Categories []string `json:"categories,omitempty"`

	// Two letters each, such as ID or US. Only for browsing.
	Countries []string `json:"countries,omitempty"`

	// 1 to 100, 50 when left out.
	Limit *int64 `json:"limit,omitempty"`

	// Words to search for. Without them the channels of `view` are listed.
	Query *string `json:"query,omitempty"`

	// Which public channels to show. One of recommended, trending, popular, new, featured.
	View *string `json:"view,omitempty"`
}

// ChannelsFile is what Channels.File takes.
type ChannelsFile struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Channel string `json:"channel"`

	// The number of the post in its channel, from `channels.messages`.
	ServerID int64 `json:"server_id"`
}

// ChannelsFollow is what Channels.Follow takes.
type ChannelsFollow struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Channel string `json:"channel"`
}

// ChannelsFollowers is what Channels.Followers takes.
type ChannelsFollowers struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Channel string `json:"channel"`

	// 1 to 1000, 100 when left out.
	Limit *int64 `json:"limit,omitempty"`
}

// ChannelsGet is what Channels.Get takes.
type ChannelsGet struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Channel string `json:"channel"`
}

// ChannelsInviteAdmin is what Channels.InviteAdmin takes.
type ChannelsInviteAdmin struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Channel string `json:"channel"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	User string `json:"user"`
}

// ChannelsList is what Channels.List takes.
type ChannelsList struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`
}

// ChannelsLive is what Channels.Live takes.
type ChannelsLive struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Channel string `json:"channel"`
}

// ChannelsLiveList is what Channels.LiveList takes.
type ChannelsLiveList struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`
}

// ChannelsLiveStop is what Channels.LiveStop takes.
type ChannelsLiveStop struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Channel string `json:"channel"`
}

// ChannelsMessages is what Channels.Messages takes.
type ChannelsMessages struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Channel string `json:"channel"`

	// Only messages before this `server_id`.
	Before *int64 `json:"before,omitempty"`

	// 1 to 100, 50 when left out.
	Limit *int64 `json:"limit,omitempty"`
}

// ChannelsMute is what Channels.Mute takes.
type ChannelsMute struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Channel string `json:"channel"`
}

// ChannelsPreview is what Channels.Preview takes.
type ChannelsPreview struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The link of the channel, or the code at its end.
	Invite string `json:"invite"`
}

// ChannelsReact is what Channels.React takes.
type ChannelsReact struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Channel string `json:"channel"`

	// The number of the post in its channel, from `channels.messages`.
	ServerID int64 `json:"server_id"`

	// One emoji. Empty takes your reaction back.
	Emoji *string `json:"emoji,omitempty"`
}

// ChannelsRemovePicture is what Channels.RemovePicture takes.
type ChannelsRemovePicture struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Channel string `json:"channel"`
}

// ChannelsSeen is what Channels.Seen takes.
type ChannelsSeen struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Channel string `json:"channel"`

	// The `server_id` of each post.
	Posts []int64 `json:"posts"`
}

// ChannelsSetPicture is what Channels.SetPicture takes.
type ChannelsSetPicture struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Channel string `json:"channel"`

	// A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself.
	Picture Media `json:"picture"`
}

// ChannelsTransfer is what Channels.Transfer takes.
type ChannelsTransfer struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Channel string `json:"channel"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	User string `json:"user"`
}

// ChannelsUnfollow is what Channels.Unfollow takes.
type ChannelsUnfollow struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Channel string `json:"channel"`
}

// ChannelsUninviteAdmin is what Channels.UninviteAdmin takes.
type ChannelsUninviteAdmin struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Channel string `json:"channel"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	User string `json:"user"`
}

// ChannelsUnmute is what Channels.Unmute takes.
type ChannelsUnmute struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Channel string `json:"channel"`
}

// ChannelsUpdate is what Channels.Update takes.
type ChannelsUpdate struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Channel string `json:"channel"`

	// What the channel is about.
	Description *string `json:"description,omitempty"`

	// The name of the channel.
	Name *string `json:"name,omitempty"`
}

// ChatsArchive is what Chats.Archive takes.
type ChatsArchive struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Chat string `json:"chat"`
}

// ChatsChangeAll is what Chats.ChangeAll takes.
type ChatsChangeAll struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The `next` of the answer before.
	After *string `json:"after,omitempty"`

	// Only chats whose newest message is older than this, in unix seconds.
	Before *int64 `json:"before,omitempty"`

	// What happens to each chat. `clear` and `delete` count on all devices of this number and cannot be undone.
	Change ToAll `json:"change"`

	// Keep the messages with a star. Only for `clear`.
	KeepStarred *bool `json:"keep_starred,omitempty"`

	// Only `person` or `group` chats. All when left out.
	Kind *string `json:"kind,omitempty"`
}

// ChatsClear is what Chats.Clear takes.
type ChatsClear struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Chat string `json:"chat"`

	// The files stay on the phone. Only the messages go.
	KeepMedia *bool `json:"keep_media,omitempty"`

	// Starred messages stay.
	KeepStarred *bool `json:"keep_starred,omitempty"`
}

// ChatsDelete is what Chats.Delete takes.
type ChatsDelete struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Chat string `json:"chat"`

	// The files stay on the phone. Only the messages go.
	KeepMedia *bool `json:"keep_media,omitempty"`
}

// ChatsDisappearing is what Chats.Disappearing takes.
type ChatsDisappearing struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Chat string `json:"chat"`

	// How long new messages stay, such as 86400 for a day. 0 turns it off.
	Seconds int64 `json:"seconds"`
}

// ChatsGet is what Chats.Get takes.
type ChatsGet struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Chat string `json:"chat"`
}

// ChatsList is what Chats.List takes.
type ChatsList struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Only archived chats, or only chats that are not archived. All chats when left out.
	Archived *bool `json:"archived,omitempty"`

	// Only chats with a person, only groups or only channels. One of person, group, channel, list.
	Kind *string `json:"kind,omitempty"`

	// Only chats with this label, by its id or its name.
	Label *string `json:"label,omitempty"`

	// 1 to 500, 50 when left out.
	Limit *int64 `json:"limit,omitempty"`

	// Only muted chats, or only chats that make a sound.
	Muted *bool `json:"muted,omitempty"`

	// How many to leave out from the beginning, for the next page.
	Offset *int64 `json:"offset,omitempty"`

	// Also give the address of the picture of each chat. One that is not known yet is there the next time.
	Pictures *bool `json:"pictures,omitempty"`

	// Only pinned chats, or only chats that are not pinned.
	Pinned *bool `json:"pinned,omitempty"`

	// Part of the name or the number.
	Query *string `json:"query,omitempty"`

	// Only chats with a person who wrote last. An answer from the phone, a bot or your program counts, a blast does not.
	Unanswered *bool `json:"unanswered,omitempty"`

	// Only chats with unread messages.
	Unread *bool `json:"unread,omitempty"`

	// Only chats with pictures, videos, sounds, documents or stickers.
	WithFiles *bool `json:"with_files,omitempty"`
}

// ChatsLoadHistory is what Chats.LoadHistory takes.
type ChatsLoadHistory struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Chat string `json:"chat"`

	// How many older messages to ask for, 1 to 500. 50 when left out.
	Count *int64 `json:"count,omitempty"`
}

// ChatsLock is what Chats.Lock takes.
type ChatsLock struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Chat string `json:"chat"`
}

// ChatsMute is what Chats.Mute takes.
type ChatsMute struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Chat string `json:"chat"`

	// How long. Without it the chat stays muted until you change it.
	Seconds *int64 `json:"seconds,omitempty"`
}

// ChatsPin is what Chats.Pin takes.
type ChatsPin struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Chat string `json:"chat"`
}

// ChatsRead is what Chats.Read takes.
type ChatsRead struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Chat string `json:"chat"`
}

// ChatsTyping is what Chats.Typing takes.
type ChatsTyping struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Chat string `json:"chat"`

	// Keep showing it this long, at most 600. The next message to this chat, or `stopped`, ends it. Without this WhatsApp takes it away after some twenty seconds.
	Seconds *int64 `json:"seconds,omitempty"`

	// What the other side sees: `typing`, `recording` or `stopped`. One of typing, recording, stopped.
	State string `json:"state"`
}

// ChatsUnarchive is what Chats.Unarchive takes.
type ChatsUnarchive struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Chat string `json:"chat"`
}

// ChatsUnlock is what Chats.Unlock takes.
type ChatsUnlock struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Chat string `json:"chat"`
}

// ChatsUnmute is what Chats.Unmute takes.
type ChatsUnmute struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Chat string `json:"chat"`
}

// ChatsUnpin is what Chats.Unpin takes.
type ChatsUnpin struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Chat string `json:"chat"`
}

// ChatsUnread is what Chats.Unread takes.
type ChatsUnread struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Chat string `json:"chat"`
}

// ChatwootBringHistory is what Chatwoot.BringHistory takes.
type ChatwootBringHistory struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// 1 to 365, 3 when left out.
	Days *int64 `json:"days,omitempty"`

	// Leave pictures, videos, sounds and documents out. Their names are written instead.
	SkipFiles *bool `json:"skip_files,omitempty"`

	// Groups stay out of Chatwoot.
	SkipGroups *bool `json:"skip_groups,omitempty"`

	// Whose clock tells the days apart, such as `Europe/London`. UTC when left out.
	Timezone *string `json:"timezone,omitempty"`
}

// ChatwootConnect is what Chatwoot.Connect takes.
type ChatwootConnect struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The number in the address of Chatwoot, after `/accounts/`.
	AccountID *int64 `json:"account_id,omitempty"`

	// Also show what your programs send over the API. Each person they write to gets a conversation.
	APIMessages *bool `json:"api_messages,omitempty"`

	// Where Chatwoot reaches this gateway, such as `https://whatsapp.example.com`.
	Gateway *string `json:"gateway,omitempty"`

	// The inbox to use. Left out, one is made.
	InboxID *int64 `json:"inbox_id,omitempty"`

	// The name of an inbox that is made.
	InboxName *string `json:"inbox_name,omitempty"`

	// Leave a message on WhatsApp when an agent deletes it in Chatwoot.
	KeepDeleted *bool `json:"keep_deleted,omitempty"`

	// Leave a chat unread on WhatsApp when an agent answers it.
	KeepUnread *bool `json:"keep_unread,omitempty"`

	// The language of what the gateway itself writes to the agents: `en`, `id`, `pt` or `es`.
	Language *Language `json:"language,omitempty"`

	// When the number is no longer linked, tell the agent who answers a link that links it again. Whoever reads that conversation in Chatwoot can use it, once. The browser of an agent has to reach `gateway` for it.
	LinkPage *bool `json:"link_page,omitempty"`

	// Start a new conversation when the last one is resolved. Otherwise that one opens again.
	NewConversation *bool `json:"new_conversation,omitempty"`

	// Send links without a preview.
	NoPreviews *bool `json:"no_previews,omitempty"`

	// Nothing goes to Chatwoot or comes from it until you turn this off.
	Paused *bool `json:"paused,omitempty"`

	// New conversations wait as pending, for a bot to look at them first.
	Pending *bool `json:"pending,omitempty"`

	// Show what is written on the phone as a private note, and not as an answer.
	PhoneAsNote *bool `json:"phone_as_note,omitempty"`

	// Proves that a request comes from Chatwoot. Taken from the inbox when you leave it out. Never shown again.
	Secret *string `json:"secret,omitempty"`

	// Write the name of the agent above each answer.
	Sign *bool `json:"sign,omitempty"`

	// Chats that stay out of Chatwoot.
	SkipChats []Address `json:"skip_chats,omitempty"`

	// Groups stay out of Chatwoot.
	SkipGroups *bool `json:"skip_groups,omitempty"`

	// Point the inbox here, also when it sends its messages to another address now.
	TakeOver *bool `json:"take_over,omitempty"`

	// The access token of an administrator, from the profile settings of Chatwoot. Never shown again.
	Token *string `json:"token,omitempty"`

	// Where Chatwoot is, such as `https://chat.example.com`.
	URL *string `json:"url,omitempty"`
}

// ChatwootDisconnect is what Chatwoot.Disconnect takes.
type ChatwootDisconnect struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`
}

// ChatwootGet is what Chatwoot.Get takes.
type ChatwootGet struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`
}

// ChatwootHistory is what Chatwoot.History takes.
type ChatwootHistory struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`
}

// CloudAnalytics is what Cloud.Analytics takes.
type CloudAnalytics struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// What to count: messages, conversations or templates. One of messages, conversations, pricing, templates.
	About string `json:"about"`

	// Unix time in seconds.
	End int64 `json:"end"`

	// `DAY` when left out. Messages also know `HALF_HOUR` and `MONTH`, the others `HALF_HOUR`, `DAILY` and `MONTHLY`.
	Granularity *string `json:"granularity,omitempty"`

	// Unix time in seconds.
	Start int64 `json:"start"`

	// Meta's ids of the templates to count, at most 10.
	Templates []string `json:"templates,omitempty"`
}

// CloudChangeFlow is what Cloud.ChangeFlow takes.
type CloudChangeFlow struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Meta's id of the flow, from `cloud.flows`.
	Flow string `json:"flow"`

	// The new kinds of the flow, such as `SIGN_UP` or `SURVEY`.
	Categories []string `json:"categories,omitempty"`

	// Where phones ask for the next screen.
	EndpointUri *string `json:"endpoint_uri,omitempty"`

	// The new name of the flow.
	Name *string `json:"name,omitempty"`
}

// CloudChangeQRCode is what Cloud.ChangeQRCode takes.
type CloudChangeQRCode struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The code, from `cloud.qr_codes`.
	Code string `json:"code"`

	// The new text. The printed code goes on working.
	Text string `json:"text"`
}

// CloudChangeShop is what Cloud.ChangeShop takes.
type CloudChangeShop struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// People can put products into a cart.
	IsCartEnabled *bool `json:"is_cart_enabled,omitempty"`

	// People see the catalog on the profile.
	IsCatalogVisible *bool `json:"is_catalog_visible,omitempty"`
}

// CloudChangeTemplate is what Cloud.ChangeTemplate takes.
type CloudChangeTemplate struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Meta's id of the template, from `cloud.templates`.
	Template string `json:"template"`

	// `MARKETING`, `UTILITY` or `AUTHENTICATION`.
	Category *string `json:"category,omitempty"`

	// All its parts, also those that stay the same.
	Components []any `json:"components,omitempty"`
}

// CloudConnect is what Cloud.Connect takes.
type CloudConnect struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the WhatsApp Business account that the number belongs to.
	AccountID string `json:"account_id"`

	// The secret of your app at Meta. It proves that a webhook really comes from Meta.
	AppSecret string `json:"app_secret"`

	// The id of the catalog whose products this number shows.
	CatalogID *string `json:"catalog_id,omitempty"`

	// Where Meta reaches this gateway, such as `https://whatsapp.example.com`. With it, WavePost points the webhook of the number here by itself, and you change nothing in Meta's dashboard.
	Gateway *string `json:"gateway,omitempty"`

	// Meta's id of the phone number, a long number that is not the phone number itself.
	PhoneNumberID string `json:"phone_number_id"`

	// Another address for Meta's API, for a proxy of your own or for tests.
	Server *string `json:"server,omitempty"`

	// The access token of a system user, with the rights `whatsapp_business_messaging` and `whatsapp_business_management`. Nothing shows it again.
	Token string `json:"token"`

	// The version of Meta's API, such as `v27.0`. The newest one that this WavePost knows when left out.
	Version *string `json:"version,omitempty"`
}

// CloudCopyFlows is what Cloud.CopyFlows takes.
type CloudCopyFlows struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The account that has them now.
	FromAccount string `json:"from_account"`

	// The names of the flows. All of them when left out.
	Names []string `json:"names,omitempty"`
}

// CloudCreateFlow is what Cloud.CreateFlow takes.
type CloudCreateFlow struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Such as `SIGN_UP`, `APPOINTMENT_BOOKING`, `CONTACT_US`, `SURVEY` or `OTHER`.
	Categories []string `json:"categories"`

	// Begin with a copy of this flow.
	CopyOf *string `json:"copy_of,omitempty"`

	// Where phones ask for the next screen. `cloud.flow_endpoint` shows the address of WavePost for it.
	EndpointUri *string `json:"endpoint_uri,omitempty"`

	// Its screens, in Meta's Flow JSON. They can come later, with `cloud.set_flow_json`.
	Json any `json:"json,omitempty"`

	// What you call the flow. Customers do not see it.
	Name string `json:"name"`

	// Publish it at once. Its screens have to be free of errors for that.
	Publish *bool `json:"publish,omitempty"`
}

// CloudCreateQRCode is what Cloud.CreateQRCode takes.
type CloudCreateQRCode struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Also give a picture: `PNG` or `SVG`. `PNG` when left out.
	Picture *string `json:"picture,omitempty"`

	// What stands in the chat before the person sends it.
	Text string `json:"text"`
}

// CloudCreateTemplate is what Cloud.CreateTemplate takes.
type CloudCreateTemplate struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Let Meta put it into another category in place of refusing it.
	AllowCategoryChange *bool `json:"allow_category_change,omitempty"`

	// `MARKETING`, `UTILITY` or `AUTHENTICATION`.
	Category string `json:"category"`

	// Its parts, in Meta's own form: `[{"type": "BODY", "text": "Hi {{1}}", "example": {"body_text": [["Ben"]]}}]`.
	Components []any `json:"components"`

	// Such as `id` or `en_US`.
	Language string `json:"language"`

	// Small letters, digits and `_`.
	Name string `json:"name"`

	// `NAMED` when the fields have names, such as `{{order}}`. Numbers, such as `{{1}}`, when left out.
	ParameterFormat *string `json:"parameter_format,omitempty"`
}

// CloudDeleteFlow is what Cloud.DeleteFlow takes.
type CloudDeleteFlow struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Meta's id of the flow, from `cloud.flows`.
	Flow string `json:"flow"`
}

// CloudDeleteMedia is what Cloud.DeleteMedia takes.
type CloudDeleteMedia struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Meta's id of the file.
	Media string `json:"media"`
}

// CloudDeleteQRCode is what Cloud.DeleteQRCode takes.
type CloudDeleteQRCode struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The code, from `cloud.qr_codes`.
	Code string `json:"code"`
}

// CloudDeleteTemplate is what Cloud.DeleteTemplate takes.
type CloudDeleteTemplate struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The name of the template. It goes in every language, unless you name one with `template`.
	Name string `json:"name"`

	// Meta's id of the one language to delete.
	Template *string `json:"template,omitempty"`
}

// CloudDeregister is what Cloud.Deregister takes.
type CloudDeregister struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`
}

// CloudDisconnect is what Cloud.Disconnect takes.
type CloudDisconnect struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`
}

// CloudFlow2 is what Cloud.Flow takes.
type CloudFlow2 struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Meta's id of the flow, from `cloud.flows`.
	Flow string `json:"flow"`
}

// CloudFlowEndpoint is what Cloud.FlowEndpoint takes.
type CloudFlowEndpoint struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`
}

// CloudFlowJson is what Cloud.FlowJson takes.
type CloudFlowJson struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Meta's id of the flow, from `cloud.flows`.
	Flow string `json:"flow"`
}

// CloudFlowMetrics is what Cloud.FlowMetrics takes.
type CloudFlowMetrics struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Meta's id of the flow, from `cloud.flows`.
	Flow string `json:"flow"`

	// `DAY` when left out, or `HOUR` or `LIFETIME`.
	Granularity *string `json:"granularity,omitempty"`

	// Which figure to read. One of request_count, request_error, request_error_rate, request_latency_seconds_ceil, availability.
	Metric string `json:"metric"`

	// The first day, as `2026-12-01`.
	Since string `json:"since"`

	// The last day, as `2026-12-31`.
	Until string `json:"until"`
}

// CloudFlows is what Cloud.Flows takes.
type CloudFlows struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Goes on after an earlier page.
	After *string `json:"after,omitempty"`

	// At most this many, 100 when left out.
	Limit *int64 `json:"limit,omitempty"`
}

// CloudGet is what Cloud.Get takes.
type CloudGet struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`
}

// CloudGraph is what Cloud.Graph takes.
type CloudGraph struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The JSON to send.
	Body any `json:"body,omitempty"`

	// The verb of the request.
	Method GraphVerb `json:"method"`

	// The path below the version. `{number}`, `{account}` and `{catalog}` stand for the ids of this device, as in `{account}/assigned_users`.
	Path string `json:"path"`

	// What stands behind the question mark.
	Query map[string]string `json:"query,omitempty"`
}

// CloudMedia2 is what Cloud.Media takes.
type CloudMedia2 struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Meta's id of the file.
	Media string `json:"media"`
}

// CloudMediaFile is what Cloud.MediaFile takes.
type CloudMediaFile struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Meta's id of the file.
	Media string `json:"media"`
}

// CloudNumbers is what Cloud.Numbers takes.
type CloudNumbers struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Goes on after an earlier page.
	After *string `json:"after,omitempty"`

	// At most this many, 100 when left out.
	Limit *int64 `json:"limit,omitempty"`
}

// CloudPublishFlow is what Cloud.PublishFlow takes.
type CloudPublishFlow struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Meta's id of the flow, from `cloud.flows`.
	Flow string `json:"flow"`
}

// CloudQRCode is what Cloud.QRCode takes.
type CloudQRCode struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The code, from `cloud.qr_codes`.
	Code string `json:"code"`
}

// CloudQRCodes is what Cloud.QRCodes takes.
type CloudQRCodes struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Goes on after an earlier page.
	After *string `json:"after,omitempty"`

	// At most this many, 100 when left out.
	Limit *int64 `json:"limit,omitempty"`
}

// CloudRegister is what Cloud.Register takes.
type CloudRegister struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// 6 digits. Meta asks for them whenever this number is registered again.
	Pin string `json:"pin"`
}

// CloudRequestCode is what Cloud.RequestCode takes.
type CloudRequestCode struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Whether the code comes by SMS or in a call.
	By CodeBy `json:"by"`

	// The language of the message or the voice, such as `id` or `en_US`.
	Language string `json:"language"`
}

// CloudRetireFlow is what Cloud.RetireFlow takes.
type CloudRetireFlow struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Meta's id of the flow, from `cloud.flows`.
	Flow string `json:"flow"`
}

// CloudSetFlowEndpoint is what Cloud.SetFlowEndpoint takes.
type CloudSetFlowEndpoint struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Your address that says which screen comes next. It gets what the person filled in as JSON, and answers with `{"screen": "...", "data": {...}}`. Without it, this only answers Meta's checks.
	ForwardURL *string `json:"forward_url,omitempty"`

	// Your own RSA key of 2048 bits or more, as `openssl genpkey` writes it. One is made here when left out, and then it never leaves this server.
	PrivateKey *string `json:"private_key,omitempty"`
}

// CloudSetFlowJson is what Cloud.SetFlowJson takes.
type CloudSetFlowJson struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Meta's id of the flow, from `cloud.flows`.
	Flow string `json:"flow"`

	// All its screens, in Meta's Flow JSON.
	Json any `json:"json"`
}

// CloudSetPin is what Cloud.SetPin takes.
type CloudSetPin struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// 6 digits. Meta asks for them whenever this number is registered again.
	Pin string `json:"pin"`
}

// CloudShop2 is what Cloud.Shop takes.
type CloudShop2 struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`
}

// CloudSignUp is what Cloud.SignUp takes.
type CloudSignUp = SignUp

// CloudTemplate2 is what Cloud.Template takes.
type CloudTemplate2 struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Meta's id of the template, from `cloud.templates`.
	Template string `json:"template"`
}

// CloudTemplates is what Cloud.Templates takes.
type CloudTemplates struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Goes on after an earlier page.
	After *string `json:"after,omitempty"`

	// `MARKETING`, `UTILITY` or `AUTHENTICATION`.
	Category *string `json:"category,omitempty"`

	// Such as `id` or `en_US`.
	Language *string `json:"language,omitempty"`

	// At most this many, 100 when left out.
	Limit *int64 `json:"limit,omitempty"`

	// Only the templates of this name.
	Name *string `json:"name,omitempty"`

	// Such as `APPROVED`, `PENDING` or `REJECTED`.
	Status *string `json:"status,omitempty"`
}

// CloudToken2 is what Cloud.Token takes.
type CloudToken2 struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`
}

// CloudUploadMedia is what Cloud.UploadMedia takes.
type CloudUploadMedia struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	File Media `json:"file"`
}

// CloudVerifyCode is what Cloud.VerifyCode takes.
type CloudVerifyCode struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The digits that came by SMS or by voice.
	Code string `json:"code"`
}

// CodesCheck is what Codes.Check takes.
type CodesCheck struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// What the person typed. Spaces do not matter.
	Code string `json:"code"`

	// The phone number the code went to.
	To Address `json:"to"`
}

// CodesSend is what Codes.Send takes.
type CodesSend struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The name of your app, for the text.
	App *string `json:"app,omitempty"`

	// How many digits, 4 to 8. 6 when left out.
	Digits *int64 `json:"digits,omitempty"`

	// How long it works, 1 to 60 minutes. 5 when left out.
	Minutes *int64 `json:"minutes,omitempty"`

	// Your own text, in any language, with `{{code}}` in it. `{{app}}` and `{{minutes}}` are filled in too. From a number on the official API people get the words of Meta's template in its place.
	Text *string `json:"text,omitempty"`

	// The phone number with its country code.
	To Address `json:"to"`
}

// CommunitiesAdd is what Communities.Add takes.
type CommunitiesAdd struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Community string `json:"community"`

	// The people it is about: phone numbers or ids.
	Participants []string `json:"participants"`
}

// CommunitiesClose is what Communities.Close takes.
type CommunitiesClose struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Community string `json:"community"`
}

// CommunitiesCreate is what Communities.Create takes.
type CommunitiesCreate struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// People need approval before they join.
	ApproveMembers *bool `json:"approve_members,omitempty"`

	// What the community is about.
	Description *string `json:"description,omitempty"`

	// Members may add groups without being admin.
	MembersCanAddGroups *bool `json:"members_can_add_groups,omitempty"`

	// The name of the community.
	Name string `json:"name"`
}

// CommunitiesDemote is what Communities.Demote takes.
type CommunitiesDemote struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Community string `json:"community"`

	// The people it is about: phone numbers or ids.
	Participants []string `json:"participants"`
}

// CommunitiesGroups is what Communities.Groups takes.
type CommunitiesGroups struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Community string `json:"community"`
}

// CommunitiesJoinGroup is what Communities.JoinGroup takes.
type CommunitiesJoinGroup struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Community string `json:"community"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Group string `json:"group"`
}

// CommunitiesLink is what Communities.Link takes.
type CommunitiesLink struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Community string `json:"community"`

	// The ids of the groups.
	Groups []string `json:"groups"`
}

// CommunitiesList is what Communities.List takes.
type CommunitiesList struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`
}

// CommunitiesParticipants is what Communities.Participants takes.
type CommunitiesParticipants struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Community string `json:"community"`
}

// CommunitiesPromote is what Communities.Promote takes.
type CommunitiesPromote struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Community string `json:"community"`

	// The people it is about: phone numbers or ids.
	Participants []string `json:"participants"`
}

// CommunitiesRemove is what Communities.Remove takes.
type CommunitiesRemove struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Community string `json:"community"`

	// The people it is about: phone numbers or ids.
	Participants []string `json:"participants"`
}

// CommunitiesUnlink is what Communities.Unlink takes.
type CommunitiesUnlink struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Community string `json:"community"`

	// The ids of the groups.
	Groups []string `json:"groups"`

	// Also remove people who are in none of the other groups.
	RemoveOrphans *bool `json:"remove_orphans,omitempty"`
}

// ContactsBlock is what Contacts.Block takes.
type ContactsBlock struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Contact string `json:"contact"`
}

// ContactsBlocked is what Contacts.Blocked takes.
type ContactsBlocked struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`
}

// ContactsByUsername is what Contacts.ByUsername takes.
type ContactsByUsername struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The WhatsApp username, with or without `@`.
	Username string `json:"username"`

	// The key some people ask for before a stranger may write to them.
	Key *string `json:"key,omitempty"`
}

// ContactsCheck is what Contacts.Check takes.
type ContactsCheck struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// At most 500 at a time.
	Phones []Address `json:"phones"`
}

// ContactsErase is what Contacts.Erase takes.
type ContactsErase struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Contact string `json:"contact"`
}

// ContactsExport is what Contacts.Export takes.
type ContactsExport struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Contact string `json:"contact"`

	// `next` of the answer before this one.
	Before *int64 `json:"before,omitempty"`

	// Messages in one answer, at most 1000.
	Limit *int64 `json:"limit,omitempty"`
}

// ContactsGet is what Contacts.Get takes.
type ContactsGet struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Contact string `json:"contact"`
}

// ContactsInfo is what Contacts.Info takes.
type ContactsInfo struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Contact string `json:"contact"`
}

// ContactsList is what Contacts.List takes.
type ContactsList struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Only people this number blocked, or only people it did not block.
	Blocked *bool `json:"blocked,omitempty"`

	// Only people with this own field, as `name=value`, such as `city=Lisbon`.
	Field *string `json:"field,omitempty"`

	// 1 to 1000, 100 when left out.
	Limit *int64 `json:"limit,omitempty"`

	// How many to leave out from the beginning, for the next page.
	Offset *int64 `json:"offset,omitempty"`

	// Part of a name, a username, a number or a hidden id.
	Query *string `json:"query,omitempty"`

	// Only people in the address book of the phone, or only people who are not in it.
	Saved *bool `json:"saved,omitempty"`
}

// ContactsMuteStatus is what Contacts.MuteStatus takes.
type ContactsMuteStatus struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Contact string `json:"contact"`
}

// ContactsPicture is what Contacts.Picture takes.
type ContactsPicture struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Contact string `json:"contact"`

	// The small picture, which arrives faster.
	Small *bool `json:"small,omitempty"`
}

// ContactsPresence is what Contacts.Presence takes.
type ContactsPresence struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Contact string `json:"contact"`
}

// ContactsRemove is what Contacts.Remove takes.
type ContactsRemove struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Contact string `json:"contact"`
}

// ContactsReport is what Contacts.Report takes.
type ContactsReport struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Contact string `json:"contact"`
}

// ContactsSave is what Contacts.Save takes.
type ContactsSave struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Contact string `json:"contact"`

	// The short name, which the app uses when it speaks to somebody.
	FirstName *string `json:"first_name,omitempty"`

	// The full name for the address book.
	Name string `json:"name"`

	// Also save it in the address book of the phone.
	OnPhone *bool `json:"on_phone,omitempty"`
}

// ContactsSetFields is what Contacts.SetFields takes.
type ContactsSetFields struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Contact string `json:"contact"`

	// Only the fields that change, such as `{"customer": 4711, "city": "Lisbon"}`. `null` takes one away.
	Fields map[string]any `json:"fields"`
}

// ContactsSetNote is what Contacts.SetNote takes.
type ContactsSetNote struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Contact string `json:"contact"`

	// An empty note removes it.
	Note string `json:"note"`
}

// ContactsUnblock is what Contacts.Unblock takes.
type ContactsUnblock struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Contact string `json:"contact"`
}

// ContactsUnmuteStatus is what Contacts.UnmuteStatus takes.
type ContactsUnmuteStatus struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Contact string `json:"contact"`
}

// ContactsUnwatch is what Contacts.Unwatch takes.
type ContactsUnwatch struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Contact string `json:"contact"`
}

// ContactsWatch is what Contacts.Watch takes.
type ContactsWatch struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Contact string `json:"contact"`
}

// DevicesAnswerPasskey is what Devices.AnswerPasskey takes.
type DevicesAnswerPasskey struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the message, from the answer to sending it or from an event.
	ID string `json:"id"`

	// As the browser gives it.
	RawId string `json:"rawId"`

	// As the browser gives it.
	Response PasskeyProof `json:"response"`

	// As the browser gives it: `public-key`.
	Type string `json:"type"`
}

// DevicesBucket is what Devices.Bucket takes.
type DevicesBucket struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`
}

// DevicesChangeSettings is what Devices.ChangeSettings takes.
type DevicesChangeSettings struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Let another number take over this device with its chats and history. Without it, WavePost unlinks the other number again, so the chats of two numbers never mix.
	AllowOtherNumber *bool `json:"allow_other_number,omitempty"`

	// For a number on the official API: the template at Meta that carries its login codes. Meta takes codes in no other message. It is of the category `AUTHENTICATION`, with a button that copies the code.
	CodeTemplate *CodeTemplate `json:"code_template,omitempty"`

	// Fetch each file that arrives at once, when it has at most so many megabytes. 0 leaves it with WhatsApp until somebody opens it, and WhatsApp removes old files.
	FetchFilesMb *int64 `json:"fetch_files_mb,omitempty"`

	// Your own notes about this device, such as `{"branch": "Lisbon", "customer": 4711}`. WhatsApp never sees them.
	Fields map[string]any `json:"fields,omitempty"`

	// How many days of earlier messages the phone hands over when the number is linked, up to 1095. 0 takes none, and left out WhatsApp chooses. It counts the next time the number is linked.
	HistoryDays *int64 `json:"history_days,omitempty"`

	// How many megabytes of earlier messages the phone may hand over at most when the number is linked, up to 102400. Left out, WhatsApp chooses. It counts the next time the number is linked.
	HistoryMb *int64 `json:"history_mb,omitempty"`

	// The picture beside that name. It counts the next time the number is linked. With `history_days` above 90 it is always the one of Windows.
	IconOnPhone *Icon `json:"icon_on_phone,omitempty"`

	// Posts in channels are not stored and not told.
	IgnoreChannels *bool `json:"ignore_channels,omitempty"`

	// Do not store messages of groups, and send no webhooks for them.
	IgnoreGroups *bool `json:"ignore_groups,omitempty"`

	// Statuses of contacts are not stored and not told.
	IgnoreStatuses *bool `json:"ignore_statuses,omitempty"`

	// For `important_via` on the official API: a template at Meta with one blank, which takes the whole text. Meta wants one for people who did not write to that number in the last 24 hours.
	ImportantTemplate *ImportantTemplate `json:"important_template,omitempty"`

	// The device that carries the messages marked `important` while WhatsApp restricts this number or its phone is logged out: one on the official API, or one that hands its messages to your program, for SMS for example.
	ImportantVia *string `json:"important_via,omitempty"`

	// Keep the words and the file of a message that its writer deletes for everyone. `deleted_at` says that it was deleted.
	KeepDeleted *bool `json:"keep_deleted,omitempty"`

	// Keep only so many of the newest messages in each chat. Older ones are removed once an hour. Without a number the settings of the server decide.
	KeepPerChat *int64 `json:"keep_per_chat,omitempty"`

	// Show a preview of the first link in every text this number sends, also when the request does not ask for one.
	LinkPreviews *bool `json:"link_previews,omitempty"`

	// Send read receipts for every message that arrives.
	MarkRead *bool `json:"mark_read,omitempty"`

	// The name your phone shows for WavePost under Linked devices. It counts the next time the number is linked.
	NameOnPhone *string `json:"name_on_phone,omitempty"`

	// New chats this device may start per day. When left out it grows with the age of the link: 20 on the first day, no limit after a month. 0 means no limit.
	NewChatsPerDay *int64 `json:"new_chats_per_day,omitempty"`

	// New chats this device may start per minute. The server's setting counts when left out. 0 means no limit.
	NewChatsPerMinute *int64 `json:"new_chats_per_minute,omitempty"`

	// This number only sends. What people write to it stays on the phone: it is not stored here, not told to your programs and sets off no rule. Receipts still come, and the words that end the blasts still work.
	OnlySend *bool `json:"only_send,omitempty"`

	// Whoever sends exactly one of these words gets blasts again.
	OptInWords []string `json:"opt_in_words,omitempty"`

	// Sent once to a person who opts out.
	OptOutReply *string `json:"opt_out_reply,omitempty"`

	// Whoever sends exactly one of these words gets no more blasts.
	OptOutWords []string `json:"opt_out_words,omitempty"`

	// Mark a chat as read when this number writes in it, the way a phone does. People see then that you read them.
	ReadOnAnswer *bool `json:"read_on_answer,omitempty"`

	// How many times in a row WavePost opens a lost connection anew before it leaves the device stopped. 0 stops it at the first cut. Without a number it never gives up.
	ReconnectTries *int64 `json:"reconnect_tries,omitempty"`

	// Files that are never fetched from WhatsApp, by ending or by type, such as `exe`, `apk` or `application/zip`.
	RefusedFiles []string `json:"refused_files,omitempty"`

	// Sent to the caller after a declined call.
	RejectCallReply *string `json:"reject_call_reply,omitempty"`

	// Decline every incoming call.
	RejectCalls *bool `json:"reject_calls,omitempty"`

	// Every so many hours the number sends a message to itself, which deletes itself again. When WhatsApp does not answer it, the connection is opened anew. 0 means never.
	SelfTestHours *int64 `json:"self_test_hours,omitempty"`

	// The hours in which this number writes to people who did not write in the last 24 hours. Outside of them such a message waits for the next opening. Answers go out at any time, and so does a message with `any_hour`.
	SendHours *Hours `json:"send_hours,omitempty"`

	// Show this number as online all the time. Its phone stays silent for new messages then.
	ShowOnline *bool `json:"show_online,omitempty"`

	// Your own tags, to find and group your devices by, such as `north` or `test`.
	Tags []string `json:"tags,omitempty"`

	// Seconds a number may be away before `device.disconnected` tells your programs. A cut that ends sooner stays quiet. 0 tells every cut at once.
	TellOfflineAfter *int64 `json:"tell_offline_after,omitempty"`
}

// DevicesCheckProxy is what Devices.CheckProxy takes.
type DevicesCheckProxy struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Try this address instead of the one in use.
	Proxy *string `json:"proxy,omitempty"`
}

// DevicesConfirmPasskey is what Devices.ConfirmPasskey takes.
type DevicesConfirmPasskey struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`
}

// DevicesCreate is what Devices.Create takes.
type DevicesCreate = CreateDevice

// DevicesDelete is what Devices.Delete takes.
type DevicesDelete struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Delete it here and say nothing to WhatsApp, so that the phone goes on listing it. For a number whose session runs somewhere else now.
	KeepLink *bool `json:"keep_link,omitempty"`
}

// DevicesEndLinkPage is what Devices.EndLinkPage takes.
type DevicesEndLinkPage struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`
}

// DevicesExport is what Devices.Export takes.
type DevicesExport struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Seals the file, with 12 characters or more. The file holds the keys of the number, so nobody may open it without this.
	Password string `json:"password"`

	// Take the files of its messages along.
	WithFiles *bool `json:"with_files,omitempty"`
}

// DevicesGet is what Devices.Get takes.
type DevicesGet struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Answer once the number is connected, and after so many seconds at the latest, up to 50. `state` says which it was.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// DevicesHealth is what Devices.Health takes.
type DevicesHealth struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`
}

// DevicesImport is what Devices.Import takes.
type DevicesImport = ImportDevice

// DevicesLinkPage is what Devices.LinkPage takes.
type DevicesLinkPage struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`
}

// DevicesList is what Devices.List takes.
type DevicesList struct {
	// A part of the id, the name or the number.
	Search *string `json:"search,omitempty"`

	// Such as `logged_in` or `disconnected`.
	State *string `json:"state,omitempty"`

	// Only devices with this tag.
	Tag *string `json:"tag,omitempty"`
}

// DevicesLog is what Devices.Log takes.
type DevicesLog struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`
}

// DevicesLogout is what Devices.Logout takes.
type DevicesLogout struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`
}

// DevicesMakeLinkPage is what Devices.MakeLinkPage takes.
type DevicesMakeLinkPage struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// How long the link works, from 1 to 168 hours. 24 when you leave it out.
	Hours *int64 `json:"hours,omitempty"`

	// Who asks for the number, such as the name of your company. The page shows it.
	Name *string `json:"name,omitempty"`

	// How many times somebody may ask for codes, from 1 to 20. 5 when you leave it out.
	Tries *int64 `json:"tries,omitempty"`
}

// DevicesNewChatLimit is what Devices.NewChatLimit takes.
type DevicesNewChatLimit struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`
}

// DevicesNewChats is what Devices.NewChats takes.
type DevicesNewChats struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// How many days to look back, up to 90.
	Days *int64 `json:"days,omitempty"`
}

// DevicesPairCode is what Devices.PairCode takes.
type DevicesPairCode struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The number to link, with country code.
	Phone string `json:"phone"`
}

// DevicesPasskey is what Devices.Passkey takes.
type DevicesPasskey struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`
}

// DevicesProxy is what Devices.Proxy takes.
type DevicesProxy struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`
}

// DevicesPurge is what Devices.Purge takes.
type DevicesPurge = Purge

// DevicesQR is what Devices.QR takes.
type DevicesQR struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`
}

// DevicesReconnect is what Devices.Reconnect takes.
type DevicesReconnect struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`
}

// DevicesRemoveBucket is what Devices.RemoveBucket takes.
type DevicesRemoveBucket struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`
}

// DevicesResync is what Devices.Resync takes.
type DevicesResync struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Only the changes since the last time, instead of everything.
	OnlyNew *bool `json:"only_new,omitempty"`
}

// DevicesSetBucket is what Devices.SetBucket takes.
type DevicesSetBucket struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The name of the bucket.
	Bucket string `json:"bucket"`

	// The address of the server, such as `https://minio.example.com`. Amazon S3 when left out.
	Endpoint *string `json:"endpoint,omitempty"`

	// The name of the bucket always stands in the path of the address.
	InPath *bool `json:"in_path,omitempty"`

	// The id of the access key.
	KeyID string `json:"key_id"`

	// In front of the name of every file, such as `whatsapp/shop`.
	Prefix *string `json:"prefix,omitempty"`

	// Such as `ap-southeast-3`. Your own server rarely needs one.
	Region *string `json:"region,omitempty"`

	// The secret of the access key. Nothing shows it again.
	Secret string `json:"secret"`
}

// DevicesSetProxy is what Devices.SetProxy takes.
type DevicesSetProxy struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Such as `socks5://user:password@host:1080`. Also http and https. Nothing removes it, and the number goes through one of the shared list again. `direct` goes without any proxy, whatever the list holds.
	Proxy *string `json:"proxy,omitempty"`
}

// DevicesSetWebhook is what Devices.SetWebhook takes.
type DevicesSetWebhook struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Accept a certificate that cannot be verified. Only for a receiver on your own network.
	AcceptInvalidCertificate *bool `json:"accept_invalid_certificate,omitempty"`

	// Only events of these chats. Empty means every chat.
	Chats []Address `json:"chats,omitempty"`

	// Wait this many seconds after a message for more of the same chat, and give them in one event. Its `payload` is the first message, and `payload.messages` holds all of them. After a minute the event goes out in any case.
	CollectSeconds *int64 `json:"collect_seconds,omitempty"`

	// Put the file of a message into its event as base64 when it is at most this many megabytes. Zero puts in none.
	EmbedFilesMb *int64 `json:"embed_files_mb,omitempty"`

	// Put the message as WhatsApp sent it into its event as `payload.raw`, in the same JSON that `messages.raw` gives, where bytes are base64. Missing when `messages.raw` has nothing for it either.
	EmbedRaw *bool `json:"embed_raw,omitempty"`

	// Put the name of the event behind the address, such as `/messages-upsert`. Only with the form of Evolution API.
	EventInAddress *bool `json:"event_in_address,omitempty"`

	// Event names, or `message.*` for a group of them. Empty means every event but `message.sent`, so that a bot that answers everything never answers itself.
	Events []string `json:"events,omitempty"`

	// Whose form the events have. With `evolution_api` a receiver that was written for Evolution API goes on without a change, and `events` takes its names, such as `MESSAGES_UPSERT`. With `waha` the same goes for WAHA and names such as `message.any`, with `openwa` for OpenWA and names such as `message.received`, and with `wuzapi` or `wuzapi_json` for WuzAPI and names such as `ReadReceipt`. With `google_sheets` every message that came or went is a row in your Google Sheet: `url` is the address of the script in it and `secret` the key in that script.
	Form *Form `json:"form,omitempty"`

	// Extra headers for the receiver, such as an authorization.
	Headers map[string]string `json:"headers,omitempty"`

	// Only messages of these kinds, such as `text` or `image`. Empty means every kind. Other events are not affected.
	Kinds []string `json:"kinds,omitempty"`

	// Take one event and no more, for a program that asks something and waits for the answer. The webhook is gone when that event was delivered or given up.
	Once *bool `json:"once,omitempty"`

	// Pause this webhook by itself when this many events in a row could not be delivered. Zero never does. What comes meanwhile waits for up to a week, and one event is tried again at least every five minutes. When it is taken, all go on in their order. Saving the webhook, for example with `paused: false`, lets them go on at once.
	PauseAfterFailures *int64 `json:"pause_after_failures,omitempty"`

	// The webhook stays and gets nothing.
	Paused *bool `json:"paused,omitempty"`

	// How many times an event is sent again when the receiver does not take it. Zero means one try and no more. Left out, it is ten times within about a day.
	Retries *int64 `json:"retries,omitempty"`

	// Wait equally long before every new try: `retry_wait_seconds`, or five seconds without it.
	RetrySameWait *bool `json:"retry_same_wait,omitempty"`

	// Seconds before the second try. Each later wait is twice as long as the one before, up to eight hours. Left out, the waits go from five seconds to eight hours.
	RetryWaitSeconds *int64 `json:"retry_wait_seconds,omitempty"`

	// Signs every request. The server's own secret is used when you leave it out.
	Secret *string `json:"secret,omitempty"`

	// Nothing from channels.
	SkipChannels *bool `json:"skip_channels,omitempty"`

	// Leave out chats with one person.
	SkipDirect *bool `json:"skip_direct,omitempty"`

	// Nothing from groups.
	SkipGroups *bool `json:"skip_groups,omitempty"`

	// Leave out what this number sent itself.
	SkipOwn *bool `json:"skip_own,omitempty"`

	// No statuses of contacts.
	SkipStatuses *bool `json:"skip_statuses,omitempty"`

	// Gone after this moment, in Unix seconds.
	Until *int64 `json:"until,omitempty"`

	// Where to send the events. Several addresses are separated by commas. A queue server can stand here too: `amqp://user:password@host/vhost?queue=name` for RabbitMQ, `nats://host/subject`, `kafka://host/topic`, `sqs://key:secret@sqs.region.amazonaws.com/account/queue` or `pusher://key:secret@host/app`. Its password is shown as `***`, and stays as it is when you save it that way.
	URL *string `json:"url,omitempty"`
}

// DevicesSettings is what Devices.Settings takes.
type DevicesSettings struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`
}

// DevicesStart is what Devices.Start takes.
type DevicesStart struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`
}

// DevicesStartMany is what Devices.StartMany takes.
type DevicesStartMany = Several

// DevicesStats is what Devices.Stats takes.
type DevicesStats struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Only this chat. For a group the answer also says who wrote most.
	Chat *string `json:"chat,omitempty"`

	// This many days, today included: 1 to 366, 30 when left out.
	Days *int64 `json:"days,omitempty"`

	// One number per day, or per hour for at most 31 days. One of day, hour.
	Each *string `json:"each,omitempty"`

	// Such as `Europe/London`. Where a day begins depends on it. UTC when left out.
	TimeZone *string `json:"time_zone,omitempty"`
}

// DevicesStop is what Devices.Stop takes.
type DevicesStop struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`
}

// DevicesStopMany is what Devices.StopMany takes.
type DevicesStopMany = Several

// DevicesTest is what Devices.Test takes.
type DevicesTest struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`
}

// DevicesTestBucket is what Devices.TestBucket takes.
type DevicesTestBucket struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`
}

// DevicesWebhook is what Devices.Webhook takes.
type DevicesWebhook struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`
}

// EventsList is what Events.List takes.
type EventsList struct {
	// The `id` of the last event you have. 0 starts at the oldest that is kept, and so does leaving it out, except together with `wait_seconds`: that starts now.
	After *int64 `json:"after,omitempty"`

	// Only what happens on this device.
	Device *string `json:"device,omitempty"`

	// Only these, with commas between them: `message`, or `message.*` for a group of them. `message` is one that came in.
	Events *string `json:"events,omitempty"`

	// 1 to 1000, 100 when left out.
	Limit *int64 `json:"limit,omitempty"`

	// Wait up to this long, 1 to 50 seconds, when nothing has happened yet. The answer comes with the first event.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// FollowUpsCreate is what FollowUps.Create takes.
type FollowUpsCreate struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// What you call the follow-up in lists.
	Name string `json:"name"`

	// 1 to 20 messages, in their order.
	Steps []FollowUpStep `json:"steps"`
}

// FollowUpsDelete is what FollowUps.Delete takes.
type FollowUpsDelete struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the follow-up, from `follow_ups.list`.
	ID string `json:"id"`
}

// FollowUpsGet is what FollowUps.Get takes.
type FollowUpsGet struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the follow-up, from `follow_ups.list`.
	ID string `json:"id"`
}

// FollowUpsList is what FollowUps.List takes.
type FollowUpsList struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`
}

// FollowUpsPeople is what FollowUps.People takes.
type FollowUpsPeople struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the follow-up, from `follow_ups.list`.
	ID string `json:"id"`

	// The `n` of the last one you have, for the next page.
	Before *int64 `json:"before,omitempty"`

	// 1 to 500, 100 when left out.
	Limit *int64 `json:"limit,omitempty"`

	// Only people in this state: `waiting`, `answered`, `completed`, `stopped`, `opted_out` or `failed`.
	Status *string `json:"status,omitempty"`
}

// FollowUpsStart is what FollowUps.Start takes.
type FollowUpsStart struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the follow-up, from `follow_ups.list`.
	ID string `json:"id"`

	// 1 to 10,000 people. `{{name}}` is filled in by itself for somebody you know by name.
	People []Person `json:"people"`
}

// FollowUpsStop is what FollowUps.Stop takes.
type FollowUpsStop struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the follow-up, from `follow_ups.list`.
	ID string `json:"id"`

	// The people it ends for. Everyone who still waits when left out.
	To []string `json:"to,omitempty"`
}

// FollowUpsUpdate is what FollowUps.Update takes.
type FollowUpsUpdate struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	ID string `json:"id"`

	// What you call the follow-up in lists.
	Name *string `json:"name,omitempty"`

	// 1 to 20 messages, in their order.
	Steps []FollowUpsUpdateStepsItem `json:"steps,omitempty"`
}

type FollowUpsUpdateStepsItem struct {
	// Seconds after the message before it, or after the start. 86400 is a day.
	AfterSeconds int64 `json:"after_seconds"`

	// What to send. `{{name}}` becomes the value of the person.
	Content FollowUpsUpdateStepsItemContent `json:"content"`
}

type FollowUpsUpdateStepsItemContent struct {
	// Show a preview of the first link in the text.
	LinkPreview *bool `json:"link_preview,omitempty"`

	Text *string `json:"text,omitempty"`

	// One of text, link, image, video, gif, video_note, voice, audio, document, sticker, location, live_location, contacts, poll, quiz, event, list, buttons, carousel, product, products, catalog, order, bill, order_status, invoice, payment_request, scheduled_call, channel_invite, raw, group_invite, channel_admin_invite, album, phone_request, location_request, template, flow, other, unreadable, choice.
	Type string `json:"type"`

	Description *string `json:"description,omitempty"`

	Picture *FollowUpsUpdateStepsItemContentPicture `json:"picture,omitempty"`

	Title *string `json:"title,omitempty"`

	URL *string `json:"url,omitempty"`

	Caption *string `json:"caption,omitempty"`

	// Shrink it to 1280 pixels first, like the phone app does.
	Compress *bool `json:"compress,omitempty"`

	File *FollowUpsUpdateStepsItemContentPicture `json:"file,omitempty"`

	ViewOnce *bool `json:"view_once,omitempty"`

	Address *string `json:"address,omitempty"`

	Latitude *float64 `json:"latitude,omitempty"`

	Longitude *float64 `json:"longitude,omitempty"`

	Name *string `json:"name,omitempty"`

	AccuracyMeters *int64 `json:"accuracy_meters,omitempty"`

	// Direction in degrees from north.
	Heading *int64 `json:"heading,omitempty"`

	// Counts up with every update of the same live location.
	Sequence *int64 `json:"sequence,omitempty"`

	// Meters per second.
	Speed *float64 `json:"speed,omitempty"`

	Contacts []ContactCard `json:"contacts,omitempty"`

	// How many answers one person may pick. One when left out.
	Choices *int64 `json:"choices,omitempty"`

	EndsAt *int64 `json:"ends_at,omitempty"`

	// The people in the chat do not see who voted for what. You still do.
	HiddenVoters *bool `json:"hidden_voters,omitempty"`

	Options []string `json:"options,omitempty"`

	Question *string `json:"question,omitempty"`

	// The right answer, written exactly like in `options`.
	Correct *string `json:"correct,omitempty"`

	// Set when it was called off, which `messages.call_off` does.
	Canceled *bool `json:"canceled,omitempty"`

	// Let people bring guests.
	ExtraGuests *bool `json:"extra_guests,omitempty"`

	JoinLink *string `json:"join_link,omitempty"`

	Place *FollowUpsUpdateStepsItemContentPlace `json:"place,omitempty"`

	// Unix time in seconds.
	StartsAt *int64 `json:"starts_at,omitempty"`

	// The text on the button that opens the form.
	Button *string `json:"button,omitempty"`

	Footer *string `json:"footer,omitempty"`

	Sections any `json:"sections,omitempty"`

	Buttons []FollowUpsUpdateStepsItemContentButtonsItem `json:"buttons,omitempty"`

	// 2 to 10 cards.
	Cards []FollowUpsUpdateStepsItemContentCardsItem `json:"cards,omitempty"`

	Currency *string `json:"currency,omitempty"`

	// The business that owns the catalog.
	Owner *string `json:"owner,omitempty"`

	Price *float64 `json:"price,omitempty"`

	ProductID *string `json:"product_id,omitempty"`

	// Lower than the price, which is then shown crossed out.
	SalePrice *float64 `json:"sale_price,omitempty"`

	Items any `json:"items,omitempty"`

	// The id of the order.
	Order *string `json:"order,omitempty"`

	// The business that sells them.
	Seller *string `json:"seller,omitempty"`

	Token *string `json:"token,omitempty"`

	// The total times 1000.
	Total1000 *int64 `json:"total_1000,omitempty"`

	Bill *FollowUpsUpdateStepsItemContentBill `json:"bill,omitempty"`

	Note *string `json:"note,omitempty"`

	// The `reference` of the bill.
	Reference *string `json:"reference,omitempty"`

	// How far an order is. One of pending, processing, partially_shipped, shipped, completed, canceled.
	Status *string `json:"status,omitempty"`

	Amount *float64 `json:"amount,omitempty"`

	ExpiresAt *int64 `json:"expires_at,omitempty"`

	Video *bool `json:"video,omitempty"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Channel *string `json:"channel,omitempty"`

	// Such as `{"extendedTextMessage": {"text": "Hello"}}`. Bytes are base64. It goes out as it is, without mentions or an answer added.
	Message any `json:"message,omitempty"`

	// The code at the end of the invite link, or the one a group operation returned for this person.
	Code *string `json:"code,omitempty"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Group *string `json:"group,omitempty"`

	// What fills the blanks, in Meta's own form: `[{"type": "body", "parameters": [{"type": "text", "text": "Ben"}]}]`.
	Components []any `json:"components,omitempty"`

	// The language of the template as Meta writes it, such as `id` or `en_US`.
	Language *string `json:"language,omitempty"`

	// What the first screen gets to show.
	Data any `json:"data,omitempty"`

	// Send a flow that is not published yet, to try it.
	Draft *bool `json:"draft,omitempty"`

	// The id of the flow, or its name.
	Flow *string `json:"flow,omitempty"`

	// The first screen. Without it, the endpoint of the flow is asked.
	Screen *string `json:"screen,omitempty"`

	Kind *string `json:"kind,omitempty"`

	Reason *string `json:"reason,omitempty"`

	// Where it was picked: `list`, `buttons`, `template` or `interactive`.
	From *string `json:"from,omitempty"`

	ID *string `json:"id,omitempty"`
}

type FollowUpsUpdateStepsItemContentPicture struct {
	Base64 *string `json:"base64,omitempty"`

	ID *string `json:"id,omitempty"`

	// Found from the file itself when left out.
	Mime *string `json:"mime,omitempty"`

	// The file name people see.
	Name *string `json:"name,omitempty"`

	URL *string `json:"url,omitempty"`
}

type FollowUpsUpdateStepsItemContentPlace struct {
	Address *string `json:"address,omitempty"`

	Latitude float64 `json:"latitude"`

	Longitude float64 `json:"longitude"`

	Name *string `json:"name,omitempty"`
}

type FollowUpsUpdateStepsItemContentSectionsItem struct {
	Rows []ListRow `json:"rows"`

	Title *string `json:"title,omitempty"`
}

type FollowUpsUpdateStepsItemContentButtonsItem struct {
	ID *string `json:"id,omitempty"`

	Text *string `json:"text,omitempty"`

	// One of reply, url, call, copy, pix, other.
	Type string `json:"type"`

	URL *string `json:"url,omitempty"`

	Phone *string `json:"phone,omitempty"`

	Code *string `json:"code,omitempty"`

	Key *string `json:"key,omitempty"`

	// What a Pix key is. One of cpf, cnpj, email, phone, random.
	KeyType *string `json:"key_type,omitempty"`

	Name *string `json:"name,omitempty"`

	Params any `json:"params,omitempty"`
}

type FollowUpsUpdateStepsItemContentCardsItem struct {
	Buttons []FollowUpsUpdateStepsItemContentButtonsItem `json:"buttons"`

	// An image or a video.
	File FollowUpsUpdateStepsItemContentCardsItemFile `json:"file"`

	Footer *string `json:"footer,omitempty"`

	Text string `json:"text"`

	Title *string `json:"title,omitempty"`
}

// An image or a video.
type FollowUpsUpdateStepsItemContentCardsItemFile struct {
	Base64 *string `json:"base64,omitempty"`

	ID *string `json:"id,omitempty"`

	// Found from the file itself when left out.
	Mime *string `json:"mime,omitempty"`

	// The file name people see.
	Name *string `json:"name,omitempty"`

	URL *string `json:"url,omitempty"`
}

type FollowUpsUpdateStepsItemContentItemsItem struct {
	Caption *string `json:"caption,omitempty"`

	// An image or a video.
	File FollowUpsUpdateStepsItemContentCardsItemFile `json:"file"`
}

type FollowUpsUpdateStepsItemContentBill struct {
	// Three letters, such as `BRL`.
	Currency string `json:"currency"`

	// Nothing has to be delivered.
	Digital *bool `json:"digital,omitempty"`

	Discount *float64 `json:"discount,omitempty"`

	Items []BillLine `json:"items"`

	// The ways to pay. Without one the bill only shows what was ordered.
	Pay []FollowUpsUpdateStepsItemContentBillPayItem `json:"pay,omitempty"`

	// Your own number of the order. `messages.send_order_status` names it again.
	Reference string `json:"reference"`

	Shipping *float64 `json:"shipping,omitempty"`

	Tax *float64 `json:"tax,omitempty"`
}

type FollowUpsUpdateStepsItemContentBillPayItem struct {
	Key *string `json:"key,omitempty"`

	// What a Pix key is. One of cpf, cnpj, email, phone, random.
	KeyType *string `json:"key_type,omitempty"`

	Name *string `json:"name,omitempty"`

	// One of pix, pix_code, link, boleto, other.
	Type string `json:"type"`

	Code *string `json:"code,omitempty"`

	URL *string `json:"url,omitempty"`

	Number *string `json:"number,omitempty"`

	Settings any `json:"settings,omitempty"`
}

// GroupsAdd is what Groups.Add takes.
type GroupsAdd struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Group string `json:"group"`

	// The people it is about: phone numbers or ids.
	Participants []string `json:"participants"`
}

// GroupsApprove is what Groups.Approve takes.
type GroupsApprove struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Group string `json:"group"`

	// The people it is about: phone numbers or ids.
	Participants []string `json:"participants"`
}

// GroupsCreate is what Groups.Create takes.
type GroupsCreate struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Put the new group in this community.
	Community *Address `json:"community,omitempty"`

	// The words under the name of the group. Empty takes them away.
	Description *string `json:"description,omitempty"`

	// Messages disappear after this many seconds: 86400, 604800 or 7776000.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	// The name of the group.
	Name string `json:"name"`

	// The people to begin with. This number is in it by itself.
	Participants []Address `json:"participants,omitempty"`

	// The settings to begin with.
	Settings *GroupWishes `json:"settings,omitempty"`
}

// GroupsDemote is what Groups.Demote takes.
type GroupsDemote struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Group string `json:"group"`

	// The people it is about: phone numbers or ids.
	Participants []string `json:"participants"`
}

// GroupsDescribe is what Groups.Describe takes.
type GroupsDescribe struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Group string `json:"group"`

	// The words under the name of the group. Empty takes them away.
	Description *string `json:"description,omitempty"`
}

// GroupsGet is what Groups.Get takes.
type GroupsGet struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Group string `json:"group"`
}

// GroupsInvite is what Groups.Invite takes.
type GroupsInvite struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Group string `json:"group"`
}

// GroupsJoin is what Groups.Join takes.
type GroupsJoin struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The link of the group, or the code at its end.
	Invite string `json:"invite"`
}

// GroupsJoinPrivate is what Groups.JoinPrivate takes.
type GroupsJoinPrivate struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	Admin Address `json:"admin"`

	// The code of the invitation, from the message with it.
	Code string `json:"code"`

	// When the invitation ends, from the message with it.
	ExpiresAt int64 `json:"expires_at"`

	Group Address `json:"group"`
}

// GroupsLeave is what Groups.Leave takes.
type GroupsLeave struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Group string `json:"group"`
}

// GroupsList is what Groups.List takes.
type GroupsList struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Also ask for the people, the settings and the dates.
	Details *bool `json:"details,omitempty"`

	// 1 or more, in the order of their names. All of them when left out. A shorter answer is the last one.
	Limit *int64 `json:"limit,omitempty"`

	// Only groups with this person in them.
	Member *string `json:"member,omitempty"`

	// How many to leave out from the beginning, for the next page.
	Offset *int64 `json:"offset,omitempty"`

	// Only groups with these words in their name.
	Search *string `json:"search,omitempty"`
}

// GroupsMemberLabel is what Groups.MemberLabel takes.
type GroupsMemberLabel struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Group string `json:"group"`

	// The words beside your name in this group. Empty takes them away.
	Label *string `json:"label,omitempty"`
}

// GroupsMembersFile is what Groups.MembersFile takes.
type GroupsMembersFile struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Group string `json:"group"`
}

// GroupsPicture is what Groups.Picture takes.
type GroupsPicture struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Group string `json:"group"`

	// Read the picture of the community itself.
	Community *bool `json:"community,omitempty"`

	// The small picture, which arrives faster.
	Small *bool `json:"small,omitempty"`
}

// GroupsPreview is what Groups.Preview takes.
type GroupsPreview struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The link, or only the code at its end.
	Invite string `json:"invite"`
}

// GroupsPromote is what Groups.Promote takes.
type GroupsPromote struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Group string `json:"group"`

	// The people it is about: phone numbers or ids.
	Participants []string `json:"participants"`
}

// GroupsReject is what Groups.Reject takes.
type GroupsReject struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Group string `json:"group"`

	// The people it is about: phone numbers or ids.
	Participants []string `json:"participants"`
}

// GroupsRemove is what Groups.Remove takes.
type GroupsRemove struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Group string `json:"group"`

	// The people it is about: phone numbers or ids.
	Participants []string `json:"participants"`
}

// GroupsRemovePicture is what Groups.RemovePicture takes.
type GroupsRemovePicture struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Group string `json:"group"`
}

// GroupsRename is what Groups.Rename takes.
type GroupsRename struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Group string `json:"group"`

	// The name of the group.
	Name string `json:"name"`
}

// GroupsReport is what Groups.Report takes.
type GroupsReport struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Group string `json:"group"`

	// The ids of the messages to report.
	MessageIds []string `json:"message_ids"`
}

// GroupsReportToWhatsapp is what Groups.ReportToWhatsapp takes.
type GroupsReportToWhatsapp struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Group string `json:"group"`
}

// GroupsReports is what Groups.Reports takes.
type GroupsReports struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Group string `json:"group"`
}

// GroupsRequests is what Groups.Requests takes.
type GroupsRequests struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Group string `json:"group"`
}

// GroupsResetInvite is what Groups.ResetInvite takes.
type GroupsResetInvite struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Group string `json:"group"`
}

// GroupsSetPicture is what Groups.SetPicture takes.
type GroupsSetPicture struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Group string `json:"group"`

	// A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself.
	Picture Media `json:"picture"`
}

// GroupsSettings is what Groups.Settings takes.
type GroupsSettings struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Group string `json:"group"`

	// Members can report messages to the admins.
	AdminReports *bool `json:"admin_reports,omitempty"`

	// An admin decides about everybody who wants to join.
	ApproveMembers *bool `json:"approve_members,omitempty"`

	// Messages that were forwarded many times cannot be sent here.
	BlockFrequentlyForwarded *bool `json:"block_frequently_forwarded,omitempty"`

	// 0 turns disappearing messages off.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	// Stop people from saving media and sharing messages outside the group.
	LimitSharing *bool `json:"limit_sharing,omitempty"`

	// Every member may add people, not only admins.
	MembersCanAdd *bool `json:"members_can_add,omitempty"`

	// Every member may see and share the link.
	MembersCanShareLink *bool `json:"members_can_share_link,omitempty"`

	// Only admins change the name, the picture and the description.
	OnlyAdminsEdit *bool `json:"only_admins_edit,omitempty"`

	// Only admins write.
	OnlyAdminsSend *bool `json:"only_admins_send,omitempty"`

	// New members can read earlier messages.
	ShareHistory *bool `json:"share_history,omitempty"`
}

// GroupsStats is what Groups.Stats takes.
type GroupsStats struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The address of the group.
	Group string `json:"group"`

	// How many days back, today included, up to 366.
	Days *int64 `json:"days,omitempty"`
}

// IncomingCreate is what Incoming.Create takes.
type IncomingCreate struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The message, with places in any of its texts.
	Content Content `json:"content"`

	// It cannot wait, such as a login code: it goes out at night too, and another way while the number is restricted.
	Important *bool `json:"important,omitempty"`

	// What you call it in lists.
	Name *string `json:"name,omitempty"`

	// What tells one call from another, such as `{{id}}`. The same value sends once, as long as its message is kept.
	OnceBy *string `json:"once_by,omitempty"`

	// Sends only when each of these fields has this value, such as `{"status": "paid"}`.
	OnlyWhen map[string]string `json:"only_when,omitempty"`

	// Refuses every call that is not signed with it: HMAC-SHA256 of the body, in hex or base64. A secret that starts with `whsec_` or `v1,whsec_` needs no header, because Supabase, Clerk and others all sign the same way with it.
	Secret *string `json:"secret,omitempty"`

	// The header with the signature, such as `X-Shopify-Hmac-Sha256`, `X-WC-Webhook-Signature` or `X-Hub-Signature-256`.
	SignatureHeader *string `json:"signature_header,omitempty"`

	// Who gets the message: a phone number, a group, or a place such as `{{customer.phone}}`. A place gives a phone number with its country code, and never a group.
	To string `json:"to"`
}

// IncomingDelete is what Incoming.Delete takes.
type IncomingDelete struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the incoming webhook, from `incoming.list`.
	ID string `json:"id"`
}

// IncomingGet is what Incoming.Get takes.
type IncomingGet struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the incoming webhook, from `incoming.list`.
	ID string `json:"id"`
}

// IncomingList is what Incoming.List takes.
type IncomingList struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`
}

// IncomingRenew is what Incoming.Renew takes.
type IncomingRenew struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the incoming webhook, from `incoming.list`.
	ID string `json:"id"`
}

// IncomingTest is what Incoming.Test takes.
type IncomingTest struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the incoming webhook, from `incoming.list`.
	ID string `json:"id"`

	// What the other program would send, such as `{"phone": "447700900123", "id": 7}`.
	Fields map[string]any `json:"fields"`
}

// IncomingUpdate is what Incoming.Update takes.
type IncomingUpdate struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	ID string `json:"id"`

	// The message, with places in any of its texts.
	Content *FollowUpsUpdateStepsItemContent `json:"content,omitempty"`

	// It cannot wait, such as a login code: it goes out at night too, and another way while the number is restricted.
	Important *bool `json:"important,omitempty"`

	// What you call it in lists.
	Name *string `json:"name,omitempty"`

	// What tells one call from another, such as `{{id}}`. The same value sends once, as long as its message is kept.
	OnceBy *string `json:"once_by,omitempty"`

	// Sends only when each of these fields has this value, such as `{"status": "paid"}`.
	OnlyWhen map[string]string `json:"only_when,omitempty"`

	// Refuses every call that is not signed with it: HMAC-SHA256 of the body, in hex or base64. A secret that starts with `whsec_` or `v1,whsec_` needs no header, because Supabase, Clerk and others all sign the same way with it.
	Secret *string `json:"secret,omitempty"`

	// The header with the signature, such as `X-Shopify-Hmac-Sha256`, `X-WC-Webhook-Signature` or `X-Hub-Signature-256`.
	SignatureHeader *string `json:"signature_header,omitempty"`

	// Who gets the message: a phone number, a group, or a place such as `{{customer.phone}}`. A place gives a phone number with its country code, and never a group.
	To *string `json:"to,omitempty"`
}

// KeysChange is what Keys.Change takes.
type KeysChange struct {
	// The id of the key, from `keys.list`. It is not the key itself.
	ID string `json:"id"`

	// An empty list means all addresses.
	Addresses []string `json:"addresses,omitempty"`

	// An empty list means all devices.
	Devices []string `json:"devices,omitempty"`

	// Unix time in seconds. 0 takes the end away.
	ExpiresAt *int64 `json:"expires_at,omitempty"`

	// An empty object takes the limits away.
	Limits *KeysChangeLimits `json:"limits,omitempty"`

	// Everything that is left out stays as it is.
	Name *string `json:"name,omitempty"`

	// What the key may do from now on.
	Permissions []string `json:"permissions,omitempty"`

	// So many requests a minute at most. 0 takes the limit away.
	RequestsPerMinute *int64 `json:"requests_per_minute,omitempty"`
}

// An empty object takes the limits away.
type KeysChangeLimits struct {
	// Each message waits until a person approves it.
	Approval *bool `json:"approval,omitempty"`

	// The only hours in which it may send.
	Hours *KeysChangeLimitsHours `json:"hours,omitempty"`

	// At most this many messages in 24 hours.
	MessagesPerDay *int64 `json:"messages_per_day,omitempty"`

	// The only people and groups this key may write to. Everyone when left out.
	OnlyTo []string `json:"only_to,omitempty"`
}

// The only hours in which it may send.
type KeysChangeLimitsHours struct {
	// 0 or 7 is Sunday, 6 is Saturday. Every day when left out.
	Days []int64 `json:"days,omitempty"`

	// Such as `09:00`.
	From string `json:"from"`

	// Turns it around: every time but these hours. For an away message.
	Outside *bool `json:"outside,omitempty"`

	// Such as `Europe/London`.
	Timezone string `json:"timezone"`

	// Such as `17:00`. Earlier than `from` means the next morning.
	Until string `json:"until"`
}

// KeysCreate is what Keys.Create takes.
type KeysCreate = CreateKey

// KeysRevoke is what Keys.Revoke takes.
type KeysRevoke struct {
	// The id of the key, from `keys.list`. It is not the key itself.
	ID string `json:"id"`
}

// LabelsAdd is what Labels.Add takes.
type LabelsAdd struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the label, from `labels.list`.
	Label string `json:"label"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Chat string `json:"chat"`
}

// LabelsAddMessage is what Labels.AddMessage takes.
type LabelsAddMessage struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the label, from `labels.list`.
	Label string `json:"label"`

	// The id of the message, from the answer to sending it or from an event.
	ID string `json:"id"`
}

// LabelsDelete is what Labels.Delete takes.
type LabelsDelete struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the label, from `labels.list`.
	Label string `json:"label"`
}

// LabelsList is what Labels.List takes.
type LabelsList struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`
}

// LabelsSave is what Labels.Save takes.
type LabelsSave struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the label, from `labels.list`.
	Label string `json:"label"`

	// One of WhatsApp's 20 colours, 0 to 19. Left out, a label keeps the one it has.
	Color *int64 `json:"color,omitempty"`

	// The name of the label.
	Name string `json:"name"`
}

// LabelsTake is what Labels.Take takes.
type LabelsTake struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the label, from `labels.list`.
	Label string `json:"label"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Chat string `json:"chat"`
}

// LabelsTakeMessage is what Labels.TakeMessage takes.
type LabelsTakeMessage struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the label, from `labels.list`.
	Label string `json:"label"`

	// The id of the message, from the answer to sending it or from an event.
	ID string `json:"id"`
}

// MediaConvert is what Media.Convert takes.
type MediaConvert = Convert

// MediaDelete is what Media.Delete takes.
type MediaDelete struct {
	// The id of the stored file, from `media.upload` or from a message.
	ID string `json:"id"`
}

// MediaGet is what Media.Get takes.
type MediaGet struct {
	// The id of the stored file, from `media.upload` or from a message.
	ID string `json:"id"`
}

// MediaUpload is what Media.Upload takes.
type MediaUpload = Upload

// MessagesAnswerEvent is what Messages.AnswerEvent takes.
type MessagesAnswerEvent struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the message, from the answer to sending it or from an event.
	ID string `json:"id"`

	// Whether this number comes, does not, or may. One of going, not_going, maybe.
	Answer string `json:"answer"`

	// How many people come along, when the event allows that.
	Guests *int64 `json:"guests,omitempty"`
}

// MessagesAnswerPayment is what Messages.AnswerPayment takes.
type MessagesAnswerPayment struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the message, from the answer to sending it or from an event.
	ID string `json:"id"`

	// `decline` says no to somebody's request, `cancel` takes back your own. One of decline, cancel.
	Answer string `json:"answer"`
}

// MessagesApprove is what Messages.Approve takes.
type MessagesApprove struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the message, from the answer to sending it or from an event.
	ID string `json:"id"`
}

// MessagesAskAgain is what Messages.AskAgain takes.
type MessagesAskAgain struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the message, from the answer to sending it or from an event.
	ID string `json:"id"`
}

// MessagesCallOff is what Messages.CallOff takes.
type MessagesCallOff struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the message, from the answer to sending it or from an event.
	ID string `json:"id"`
}

// MessagesCancel is what Messages.Cancel takes.
type MessagesCancel struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the message, from the answer to sending it or from an event.
	ID string `json:"id"`
}

// MessagesComment is what Messages.Comment takes.
type MessagesComment struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the message, from the answer to sending it or from an event.
	ID string `json:"id"`

	// The words above the buttons, the cards or the list.
	Text string `json:"text"`
}

// MessagesDeleteForMe is what Messages.DeleteForMe takes.
type MessagesDeleteForMe struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the message, from the answer to sending it or from an event.
	ID string `json:"id"`

	// The files stay on the phone. Only the messages go.
	KeepMedia *bool `json:"keep_media,omitempty"`
}

// MessagesEdit is what Messages.Edit takes.
type MessagesEdit struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the message, from the answer to sending it or from an event.
	ID string `json:"id"`

	// Mention everyone in the group.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention, as in a new message. Left out, those of the message stay whose number is still in the text.
	Mentions []string `json:"mentions,omitempty"`

	// The new words. They replace the old ones.
	Text string `json:"text"`
}

// MessagesEverywhere is what Messages.Everywhere takes.
type MessagesEverywhere struct {
	// Continue from `next_before` of the page you have.
	Before *int64 `json:"before,omitempty"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Chat *string `json:"chat,omitempty"`

	// Also count all messages that fit.
	Count *bool `json:"count,omitempty"`

	// Only messages this number sent, or only messages it received.
	FromMe *bool `json:"from_me,omitempty"`

	// Only these kinds, such as `text`, `image`, `video`, `voice`, `document`, `location`, `contact` or `poll`.
	Kinds []string `json:"kinds,omitempty"`

	// 1 to 200, 50 when left out.
	Limit *int64 `json:"limit,omitempty"`

	// Skip this many. `before` is faster on long lists.
	Offset *int64 `json:"offset,omitempty"`

	// Words in the text.
	Query *string `json:"query,omitempty"`

	// Only what this person wrote, in a group for example.
	Sender *string `json:"sender,omitempty"`

	// Unix seconds.
	Since *int64 `json:"since,omitempty"`

	// Only starred messages.
	Starred *bool `json:"starred,omitempty"`

	// Only messages this number sent that got exactly this far. One of failed, queued, sending, accepted, delivered, read.
	State *string `json:"state,omitempty"`

	// Unix seconds.
	Until *int64 `json:"until,omitempty"`

	// Only pictures, videos, sounds, documents and stickers.
	WithFiles *bool `json:"with_files,omitempty"`

	// Only messages with a link in them.
	WithLinks *bool `json:"with_links,omitempty"`
}

// MessagesFile is what Messages.File takes.
type MessagesFile struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the message, from the answer to sending it or from an event.
	ID string `json:"id"`
}

// MessagesFileLink is what Messages.FileLink takes.
type MessagesFileLink struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the message, from the answer to sending it or from an event.
	ID string `json:"id"`

	// How long the link works: 1 to 10080, a day when left out.
	Minutes *int64 `json:"minutes,omitempty"`
}

// MessagesForward is what Messages.Forward takes.
type MessagesForward struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the message, from the answer to sending it or from an event.
	ID string `json:"id"`

	// Do not wait for the sending hours of the device.
	AnyHour *bool `json:"any_hour,omitempty"`

	// Your own data about the new message.
	Metadata any `json:"metadata,omitempty"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To string `json:"to"`

	// Wait up to this many seconds for WhatsApp's answer.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// MessagesGet is what Messages.Get takes.
type MessagesGet struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the message, from the answer to sending it or from an event.
	ID string `json:"id"`
}

// MessagesList is what Messages.List takes.
type MessagesList struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Continue from `next_before` of the page you have.
	Before *int64 `json:"before,omitempty"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Chat *string `json:"chat,omitempty"`

	// Also count all messages that fit.
	Count *bool `json:"count,omitempty"`

	// Only messages this number sent, or only messages it received.
	FromMe *bool `json:"from_me,omitempty"`

	// Only these kinds, such as `text`, `image`, `video`, `voice`, `document`, `location`, `contact` or `poll`.
	Kinds []string `json:"kinds,omitempty"`

	// 1 to 200, 50 when left out.
	Limit *int64 `json:"limit,omitempty"`

	// Skip this many. `before` is faster on long lists.
	Offset *int64 `json:"offset,omitempty"`

	// Words in the text.
	Query *string `json:"query,omitempty"`

	// Only what this person wrote, in a group for example.
	Sender *string `json:"sender,omitempty"`

	// Unix seconds.
	Since *int64 `json:"since,omitempty"`

	// Only starred messages.
	Starred *bool `json:"starred,omitempty"`

	// Only messages this number sent that got exactly this far. One of failed, queued, sending, accepted, delivered, read.
	State *string `json:"state,omitempty"`

	// Unix seconds.
	Until *int64 `json:"until,omitempty"`

	// Only pictures, videos, sounds, documents and stickers.
	WithFiles *bool `json:"with_files,omitempty"`

	// Only messages with a link in them.
	WithLinks *bool `json:"with_links,omitempty"`
}

// MessagesNewID is what Messages.NewID takes.
type MessagesNewID struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`
}

// MessagesOrder is what Messages.Order takes.
type MessagesOrder struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the message, from the answer to sending it or from an event.
	ID string `json:"id"`
}

// MessagesPin is what Messages.Pin takes.
type MessagesPin struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the message, from the answer to sending it or from an event.
	ID string `json:"id"`

	// 86400, 604800 or 2592000. One week when left out.
	Seconds *int64 `json:"seconds,omitempty"`
}

// MessagesPlanCall is what Messages.PlanCall takes.
type MessagesPlanCall struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Send it at once, also outside the sending hours of this device. For a login code, for example.
	AnyHour *bool `json:"any_hour,omitempty"`

	// A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
	ByPerson *bool `json:"by_person,omitempty"`

	// Set when it was called off, which `messages.call_off` does.
	Canceled *bool `json:"canceled,omitempty"`

	// The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	// Show the message as forwarded.
	Forwarded *bool `json:"forwarded,omitempty"`

	// Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
	Important *bool `json:"important,omitempty"`

	// Mention everyone in the group without listing them.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention. Write `@` and their number in the text where the name should appear.
	Mentions []Address `json:"mentions,omitempty"`

	// Your own data about this message. It comes back with the message and in its webhooks.
	Metadata any `json:"metadata,omitempty"`

	// The id of the message this one answers.
	ReplyTo *string `json:"reply_to,omitempty"`

	// Unix time in seconds to send the message at. It is sent at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// Unix time in seconds.
	StartsAt int64 `json:"starts_at"`

	// A bold line above the text.
	Title string `json:"title"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To Destination `json:"to"`

	// Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// A call with pictures.
	Video *bool `json:"video,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// MessagesPlayed is what Messages.Played takes.
type MessagesPlayed struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the message, from the answer to sending it or from an event.
	ID string `json:"id"`
}

// MessagesPractice is what Messages.Practice takes.
type MessagesPractice struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// When it was written, in unix seconds. Now when left out.
	At *int64 `json:"at,omitempty"`

	// What it says, in the form that messages have everywhere here, such as `{"type": "text", "text": "Hi"}`.
	Content Content `json:"content"`

	// Who wrote it: a phone number with country code.
	From Address `json:"from"`

	// The address of the group it was written in. Left out for a message to this device alone.
	Group *Address `json:"group,omitempty"`

	// Your own id of the message, up to 128 characters. The same id is taken once, so you can safely send it again.
	ID *string `json:"id,omitempty"`

	// The name of the person who wrote it.
	Name *string `json:"name,omitempty"`

	// The id of the message it answers.
	ReplyTo *string `json:"reply_to,omitempty"`
}

// MessagesPress is what Messages.Press takes.
type MessagesPress struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the message, from the answer to sending it or from an event.
	ID string `json:"id"`

	// The id or the text of the button or the row.
	Option string `json:"option"`

	// Wait up to this many seconds for WhatsApp's answer.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// MessagesRaw is what Messages.Raw takes.
type MessagesRaw struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the message, from the answer to sending it or from an event.
	ID string `json:"id"`
}

// MessagesReact is what Messages.React takes.
type MessagesReact struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the message, from the answer to sending it or from an event.
	ID string `json:"id"`

	// One emoji. Empty takes your reaction back.
	Emoji string `json:"emoji"`
}

// MessagesReactions is what Messages.Reactions takes.
type MessagesReactions struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the message, from the answer to sending it or from an event.
	ID string `json:"id"`
}

// MessagesRead is what Messages.Read takes.
type MessagesRead struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the message, from the answer to sending it or from an event.
	ID string `json:"id"`
}

// MessagesReceipts is what Messages.Receipts takes.
type MessagesReceipts struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the message, from the answer to sending it or from an event.
	ID string `json:"id"`
}

// MessagesRefuse is what Messages.Refuse takes.
type MessagesRefuse struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the message, from the answer to sending it or from an event.
	ID string `json:"id"`

	// For whoever wrote it. The answer of the API and the webhook carry it.
	Reason *string `json:"reason,omitempty"`
}

// MessagesReport is what Messages.Report takes.
type MessagesReport struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the message, from the answer to sending it or from an event.
	ID string `json:"id"`
}

// MessagesRequestLocation is what Messages.RequestLocation takes.
type MessagesRequestLocation struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Send it at once, also outside the sending hours of this device. For a login code, for example.
	AnyHour *bool `json:"any_hour,omitempty"`

	// A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
	ByPerson *bool `json:"by_person,omitempty"`

	// The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	// A small grey line at the end.
	Footer *string `json:"footer,omitempty"`

	// Show the message as forwarded.
	Forwarded *bool `json:"forwarded,omitempty"`

	// Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
	Important *bool `json:"important,omitempty"`

	// Mention everyone in the group without listing them.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention. Write `@` and their number in the text where the name should appear.
	Mentions []Address `json:"mentions,omitempty"`

	// Your own data about this message. It comes back with the message and in its webhooks.
	Metadata any `json:"metadata,omitempty"`

	// The id of the message this one answers.
	ReplyTo *string `json:"reply_to,omitempty"`

	// Unix time in seconds to send the message at. It is sent at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// The words above the button that shares a place.
	Text string `json:"text"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To Destination `json:"to"`

	// Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// MessagesRequestPayment is what Messages.RequestPayment takes.
type MessagesRequestPayment struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// How much, in the currency, such as `125000` or `9.95`.
	Amount float64 `json:"amount"`

	// Send it at once, also outside the sending hours of this device. For a login code, for example.
	AnyHour *bool `json:"any_hour,omitempty"`

	// A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
	ByPerson *bool `json:"by_person,omitempty"`

	// Three letters, such as `INR`.
	Currency string `json:"currency"`

	// The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	// Unix time in seconds.
	ExpiresAt *int64 `json:"expires_at,omitempty"`

	// Show the message as forwarded.
	Forwarded *bool `json:"forwarded,omitempty"`

	// Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
	Important *bool `json:"important,omitempty"`

	// Mention everyone in the group without listing them.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention. Write `@` and their number in the text where the name should appear.
	Mentions []Address `json:"mentions,omitempty"`

	// Your own data about this message. It comes back with the message and in its webhooks.
	Metadata any `json:"metadata,omitempty"`

	// A line that goes with it.
	Note *string `json:"note,omitempty"`

	// The id of the message this one answers.
	ReplyTo *string `json:"reply_to,omitempty"`

	// Unix time in seconds to send the message at. It is sent at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To Destination `json:"to"`

	// Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// MessagesRequestPhone is what Messages.RequestPhone takes.
type MessagesRequestPhone struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Send it at once, also outside the sending hours of this device. For a login code, for example.
	AnyHour *bool `json:"any_hour,omitempty"`

	// A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
	ByPerson *bool `json:"by_person,omitempty"`

	// The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	// Show the message as forwarded.
	Forwarded *bool `json:"forwarded,omitempty"`

	// Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
	Important *bool `json:"important,omitempty"`

	// Mention everyone in the group without listing them.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention. Write `@` and their number in the text where the name should appear.
	Mentions []Address `json:"mentions,omitempty"`

	// Your own data about this message. It comes back with the message and in its webhooks.
	Metadata any `json:"metadata,omitempty"`

	// The id of the message this one answers.
	ReplyTo *string `json:"reply_to,omitempty"`

	// Unix time in seconds to send the message at. It is sent at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To Destination `json:"to"`

	// Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// MessagesRevoke is what Messages.Revoke takes.
type MessagesRevoke struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the message, from the answer to sending it or from an event.
	ID string `json:"id"`
}

// MessagesSearch is what Messages.Search takes.
type MessagesSearch struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Continue from `next_before` of the page you have.
	Before *int64 `json:"before,omitempty"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Chat *string `json:"chat,omitempty"`

	// 1 to 200, 50 when left out.
	Limit *int64 `json:"limit,omitempty"`

	// Words from the message. The beginning of a word is enough.
	Query string `json:"query"`
}

// MessagesSend is what Messages.Send takes.
type MessagesSend struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Send it at once, also outside the sending hours of this device. For a login code, for example.
	AnyHour *bool `json:"any_hour,omitempty"`

	// A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
	ByPerson *bool `json:"by_person,omitempty"`

	// The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	// Show the message as forwarded.
	Forwarded *bool `json:"forwarded,omitempty"`

	// Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
	Important *bool `json:"important,omitempty"`

	// Show a preview of the first link in the text.
	LinkPreview *bool `json:"link_preview,omitempty"`

	// Mention everyone in the group without listing them.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention. Write `@` and their number in the text where the name should appear.
	Mentions []Address `json:"mentions,omitempty"`

	// Your own data about this message. It comes back with the message and in its webhooks.
	Metadata any `json:"metadata,omitempty"`

	// The id of the message this one answers.
	ReplyTo *string `json:"reply_to,omitempty"`

	// Unix time in seconds to send the message at. It is sent at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	Text *string `json:"text,omitempty"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To Destination `json:"to"`

	// One of text, link, image, video, gif, video_note, voice, audio, document, sticker, location, live_location, contacts, poll, quiz, event, list, buttons, carousel, product, products, catalog, order, bill, order_status, invoice, payment_request, scheduled_call, channel_invite, raw, group_invite, channel_admin_invite, album, phone_request, location_request, template, flow.
	Type string `json:"type"`

	// Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`

	Description *string `json:"description,omitempty"`

	Picture *Media `json:"picture,omitempty"`

	Title *string `json:"title,omitempty"`

	URL *string `json:"url,omitempty"`

	Caption *string `json:"caption,omitempty"`

	// Shrink it to 1280 pixels first, like the phone app does.
	Compress *bool `json:"compress,omitempty"`

	File *Media `json:"file,omitempty"`

	ViewOnce *bool `json:"view_once,omitempty"`

	Address *string `json:"address,omitempty"`

	Latitude *float64 `json:"latitude,omitempty"`

	Longitude *float64 `json:"longitude,omitempty"`

	Name *string `json:"name,omitempty"`

	AccuracyMeters *int64 `json:"accuracy_meters,omitempty"`

	// Direction in degrees from north.
	Heading *int64 `json:"heading,omitempty"`

	// Counts up with every update of the same live location.
	Sequence *int64 `json:"sequence,omitempty"`

	// Meters per second.
	Speed *float64 `json:"speed,omitempty"`

	Contacts []ContactCard `json:"contacts,omitempty"`

	// How many answers one person may pick. One when left out.
	Choices *int64 `json:"choices,omitempty"`

	EndsAt *int64 `json:"ends_at,omitempty"`

	// The people in the chat do not see who voted for what. You still do.
	HiddenVoters *bool `json:"hidden_voters,omitempty"`

	Options []string `json:"options,omitempty"`

	Question *string `json:"question,omitempty"`

	// The right answer, written exactly like in `options`.
	Correct *string `json:"correct,omitempty"`

	// Set when it was called off, which `messages.call_off` does.
	Canceled *bool `json:"canceled,omitempty"`

	// Let people bring guests.
	ExtraGuests *bool `json:"extra_guests,omitempty"`

	JoinLink *string `json:"join_link,omitempty"`

	Place *Place `json:"place,omitempty"`

	// Unix time in seconds.
	StartsAt *int64 `json:"starts_at,omitempty"`

	// The text on the button that opens the form.
	Button *string `json:"button,omitempty"`

	Footer *string `json:"footer,omitempty"`

	Sections any `json:"sections,omitempty"`

	Buttons []Button `json:"buttons,omitempty"`

	// 2 to 10 cards.
	Cards []Card `json:"cards,omitempty"`

	Currency *string `json:"currency,omitempty"`

	// The business that owns the catalog.
	Owner *Address `json:"owner,omitempty"`

	Price *float64 `json:"price,omitempty"`

	ProductID *string `json:"product_id,omitempty"`

	// Lower than the price, which is then shown crossed out.
	SalePrice *float64 `json:"sale_price,omitempty"`

	Items any `json:"items,omitempty"`

	// The id of the order.
	Order *string `json:"order,omitempty"`

	// The business that sells them.
	Seller *string `json:"seller,omitempty"`

	Token *string `json:"token,omitempty"`

	// The total times 1000.
	Total1000 *int64 `json:"total_1000,omitempty"`

	Bill *Bill `json:"bill,omitempty"`

	Note *string `json:"note,omitempty"`

	// The `reference` of the bill.
	Reference *string `json:"reference,omitempty"`

	Status *OrderStep `json:"status,omitempty"`

	Amount *float64 `json:"amount,omitempty"`

	ExpiresAt *int64 `json:"expires_at,omitempty"`

	Video *bool `json:"video,omitempty"`

	Channel *Address `json:"channel,omitempty"`

	// Such as `{"extendedTextMessage": {"text": "Hello"}}`. Bytes are base64. It goes out as it is, without mentions or an answer added.
	Message any `json:"message,omitempty"`

	// The code at the end of the invite link, or the one a group operation returned for this person.
	Code *string `json:"code,omitempty"`

	Group *Address `json:"group,omitempty"`

	// What fills the blanks, in Meta's own form: `[{"type": "body", "parameters": [{"type": "text", "text": "Ben"}]}]`.
	Components []any `json:"components,omitempty"`

	// The language of the template as Meta writes it, such as `id` or `en_US`.
	Language *string `json:"language,omitempty"`

	// What the first screen gets to show.
	Data any `json:"data,omitempty"`

	// Send a flow that is not published yet, to try it.
	Draft *bool `json:"draft,omitempty"`

	// The id of the flow, or its name.
	Flow *string `json:"flow,omitempty"`

	// The first screen. Without it, the endpoint of the flow is asked.
	Screen *string `json:"screen,omitempty"`
}

// MessagesSendAlbum is what Messages.SendAlbum takes.
type MessagesSendAlbum struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Send it at once, also outside the sending hours of this device. For a login code, for example.
	AnyHour *bool `json:"any_hour,omitempty"`

	// A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
	ByPerson *bool `json:"by_person,omitempty"`

	// The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	// Show the message as forwarded.
	Forwarded *bool `json:"forwarded,omitempty"`

	// Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
	Important *bool `json:"important,omitempty"`

	// 2 to 30 images or videos.
	Items []AlbumItem `json:"items"`

	// Mention everyone in the group without listing them.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention. Write `@` and their number in the text where the name should appear.
	Mentions []Address `json:"mentions,omitempty"`

	// Your own data about this message. It comes back with the message and in its webhooks.
	Metadata any `json:"metadata,omitempty"`

	// The id of the message this one answers.
	ReplyTo *string `json:"reply_to,omitempty"`

	// Unix time in seconds to send the message at. It is sent at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To Destination `json:"to"`

	// Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// MessagesSendAudio is what Messages.SendAudio takes.
type MessagesSendAudio struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Send it at once, also outside the sending hours of this device. For a login code, for example.
	AnyHour *bool `json:"any_hour,omitempty"`

	// A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
	ByPerson *bool `json:"by_person,omitempty"`

	// The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	File Media `json:"file"`

	// Show the message as forwarded.
	Forwarded *bool `json:"forwarded,omitempty"`

	// Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
	Important *bool `json:"important,omitempty"`

	// Mention everyone in the group without listing them.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention. Write `@` and their number in the text where the name should appear.
	Mentions []Address `json:"mentions,omitempty"`

	// Your own data about this message. It comes back with the message and in its webhooks.
	Metadata any `json:"metadata,omitempty"`

	// The id of the message this one answers.
	ReplyTo *string `json:"reply_to,omitempty"`

	// Unix time in seconds to send the message at. It is sent at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To Destination `json:"to"`

	// Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// MessagesSendBill is what Messages.SendBill takes.
type MessagesSendBill struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Send it at once, also outside the sending hours of this device. For a login code, for example.
	AnyHour *bool `json:"any_hour,omitempty"`

	// What is bought, what it costs and how it can be paid.
	Bill Bill `json:"bill"`

	// A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
	ByPerson *bool `json:"by_person,omitempty"`

	// The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	// An image above it.
	File *Media `json:"file,omitempty"`

	// A small grey line at the end.
	Footer *string `json:"footer,omitempty"`

	// Show the message as forwarded.
	Forwarded *bool `json:"forwarded,omitempty"`

	// Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
	Important *bool `json:"important,omitempty"`

	// Mention everyone in the group without listing them.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention. Write `@` and their number in the text where the name should appear.
	Mentions []Address `json:"mentions,omitempty"`

	// Your own data about this message. It comes back with the message and in its webhooks.
	Metadata any `json:"metadata,omitempty"`

	// The id of the message this one answers.
	ReplyTo *string `json:"reply_to,omitempty"`

	// Unix time in seconds to send the message at. It is sent at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// The words above the buttons, the cards or the list.
	Text string `json:"text"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To Destination `json:"to"`

	// Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// MessagesSendButtons is what Messages.SendButtons takes.
type MessagesSendButtons struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Send it at once, also outside the sending hours of this device. For a login code, for example.
	AnyHour *bool `json:"any_hour,omitempty"`

	// 1 to 10 buttons: a reply, a link, a call or a code to copy.
	Buttons []Button `json:"buttons"`

	// A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
	ByPerson *bool `json:"by_person,omitempty"`

	// The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	File *Media `json:"file,omitempty"`

	// A small grey line at the end.
	Footer *string `json:"footer,omitempty"`

	// Show the message as forwarded.
	Forwarded *bool `json:"forwarded,omitempty"`

	// Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
	Important *bool `json:"important,omitempty"`

	// Mention everyone in the group without listing them.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention. Write `@` and their number in the text where the name should appear.
	Mentions []Address `json:"mentions,omitempty"`

	// Your own data about this message. It comes back with the message and in its webhooks.
	Metadata any `json:"metadata,omitempty"`

	// The id of the message this one answers.
	ReplyTo *string `json:"reply_to,omitempty"`

	// Unix time in seconds to send the message at. It is sent at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// The words above the buttons, the cards or the list.
	Text string `json:"text"`

	// A bold line above the text.
	Title *string `json:"title,omitempty"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To Destination `json:"to"`

	// Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// MessagesSendCarousel is what Messages.SendCarousel takes.
type MessagesSendCarousel struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Send it at once, also outside the sending hours of this device. For a login code, for example.
	AnyHour *bool `json:"any_hour,omitempty"`

	// A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
	ByPerson *bool `json:"by_person,omitempty"`

	// 2 to 10 cards.
	Cards []Card `json:"cards"`

	// The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	// A small grey line at the end.
	Footer *string `json:"footer,omitempty"`

	// Show the message as forwarded.
	Forwarded *bool `json:"forwarded,omitempty"`

	// Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
	Important *bool `json:"important,omitempty"`

	// Mention everyone in the group without listing them.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention. Write `@` and their number in the text where the name should appear.
	Mentions []Address `json:"mentions,omitempty"`

	// Your own data about this message. It comes back with the message and in its webhooks.
	Metadata any `json:"metadata,omitempty"`

	// The id of the message this one answers.
	ReplyTo *string `json:"reply_to,omitempty"`

	// Unix time in seconds to send the message at. It is sent at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// The words above the buttons, the cards or the list.
	Text string `json:"text"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To Destination `json:"to"`

	// Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// MessagesSendCatalog is what Messages.SendCatalog takes.
type MessagesSendCatalog struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Send it at once, also outside the sending hours of this device. For a login code, for example.
	AnyHour *bool `json:"any_hour,omitempty"`

	// A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
	ByPerson *bool `json:"by_person,omitempty"`

	// The line under the name of the catalog.
	Description *string `json:"description,omitempty"`

	// The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	File *Media `json:"file,omitempty"`

	// A small grey line at the end.
	Footer *string `json:"footer,omitempty"`

	// Show the message as forwarded.
	Forwarded *bool `json:"forwarded,omitempty"`

	// Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
	Important *bool `json:"important,omitempty"`

	// Mention everyone in the group without listing them.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention. Write `@` and their number in the text where the name should appear.
	Mentions []Address `json:"mentions,omitempty"`

	// Your own data about this message. It comes back with the message and in its webhooks.
	Metadata any `json:"metadata,omitempty"`

	// The business that owns the catalog.
	Owner Address `json:"owner"`

	// The id of the message this one answers.
	ReplyTo *string `json:"reply_to,omitempty"`

	// Unix time in seconds to send the message at. It is sent at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// The words above the buttons, the cards or the list.
	Text *string `json:"text,omitempty"`

	// A bold line above the text.
	Title string `json:"title"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To Destination `json:"to"`

	// Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// MessagesSendChannelAdminInvite is what Messages.SendChannelAdminInvite takes.
type MessagesSendChannelAdminInvite struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Send it at once, also outside the sending hours of this device. For a login code, for example.
	AnyHour *bool `json:"any_hour,omitempty"`

	// A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
	ByPerson *bool `json:"by_person,omitempty"`

	// The words under the invitation.
	Caption *string `json:"caption,omitempty"`

	Channel Address `json:"channel"`

	// The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	// When the invitation ends, in Unix seconds.
	ExpiresAt *int64 `json:"expires_at,omitempty"`

	// Show the message as forwarded.
	Forwarded *bool `json:"forwarded,omitempty"`

	// Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
	Important *bool `json:"important,omitempty"`

	// Mention everyone in the group without listing them.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention. Write `@` and their number in the text where the name should appear.
	Mentions []Address `json:"mentions,omitempty"`

	// Your own data about this message. It comes back with the message and in its webhooks.
	Metadata any `json:"metadata,omitempty"`

	// The name of the channel, shown on the invitation.
	Name string `json:"name"`

	// The id of the message this one answers.
	ReplyTo *string `json:"reply_to,omitempty"`

	// Unix time in seconds to send the message at. It is sent at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To Destination `json:"to"`

	// Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// MessagesSendChannelInvite is what Messages.SendChannelInvite takes.
type MessagesSendChannelInvite struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Send it at once, also outside the sending hours of this device. For a login code, for example.
	AnyHour *bool `json:"any_hour,omitempty"`

	// A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
	ByPerson *bool `json:"by_person,omitempty"`

	// The words under the file. The marks for bold and italic work here too.
	Caption *string `json:"caption,omitempty"`

	Channel Address `json:"channel"`

	// The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	// Show the message as forwarded.
	Forwarded *bool `json:"forwarded,omitempty"`

	// Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
	Important *bool `json:"important,omitempty"`

	// Mention everyone in the group without listing them.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention. Write `@` and their number in the text where the name should appear.
	Mentions []Address `json:"mentions,omitempty"`

	// Your own data about this message. It comes back with the message and in its webhooks.
	Metadata any `json:"metadata,omitempty"`

	// The name of the channel, as the invitation shows it.
	Name string `json:"name"`

	// The picture on the card.
	Picture *Media `json:"picture,omitempty"`

	// The id of the message this one answers.
	ReplyTo *string `json:"reply_to,omitempty"`

	// Unix time in seconds to send the message at. It is sent at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To Destination `json:"to"`

	// Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// MessagesSendContacts is what Messages.SendContacts takes.
type MessagesSendContacts struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Send it at once, also outside the sending hours of this device. For a login code, for example.
	AnyHour *bool `json:"any_hour,omitempty"`

	// A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
	ByPerson *bool `json:"by_person,omitempty"`

	// 1 to 100 people whose cards you send.
	Contacts []ContactCard `json:"contacts"`

	// The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	// Show the message as forwarded.
	Forwarded *bool `json:"forwarded,omitempty"`

	// Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
	Important *bool `json:"important,omitempty"`

	// Mention everyone in the group without listing them.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention. Write `@` and their number in the text where the name should appear.
	Mentions []Address `json:"mentions,omitempty"`

	// Your own data about this message. It comes back with the message and in its webhooks.
	Metadata any `json:"metadata,omitempty"`

	// The id of the message this one answers.
	ReplyTo *string `json:"reply_to,omitempty"`

	// Unix time in seconds to send the message at. It is sent at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To Destination `json:"to"`

	// Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// MessagesSendDocument is what Messages.SendDocument takes.
type MessagesSendDocument struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Send it at once, also outside the sending hours of this device. For a login code, for example.
	AnyHour *bool `json:"any_hour,omitempty"`

	// A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
	ByPerson *bool `json:"by_person,omitempty"`

	// The words under the file. The marks for bold and italic work here too.
	Caption *string `json:"caption,omitempty"`

	// The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	File Media `json:"file"`

	// Show the message as forwarded.
	Forwarded *bool `json:"forwarded,omitempty"`

	// Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
	Important *bool `json:"important,omitempty"`

	// Mention everyone in the group without listing them.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention. Write `@` and their number in the text where the name should appear.
	Mentions []Address `json:"mentions,omitempty"`

	// Your own data about this message. It comes back with the message and in its webhooks.
	Metadata any `json:"metadata,omitempty"`

	// The id of the message this one answers.
	ReplyTo *string `json:"reply_to,omitempty"`

	// Unix time in seconds to send the message at. It is sent at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To Destination `json:"to"`

	// Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// MessagesSendEvent is what Messages.SendEvent takes.
type MessagesSendEvent struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Send it at once, also outside the sending hours of this device. For a login code, for example.
	AnyHour *bool `json:"any_hour,omitempty"`

	// A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
	ByPerson *bool `json:"by_person,omitempty"`

	// Set when it was called off, which `messages.call_off` does.
	Canceled *bool `json:"canceled,omitempty"`

	// More about the event.
	Description *string `json:"description,omitempty"`

	// The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	// When the event ends, in Unix seconds.
	EndsAt *int64 `json:"ends_at,omitempty"`

	// Let people bring guests.
	ExtraGuests *bool `json:"extra_guests,omitempty"`

	// Show the message as forwarded.
	Forwarded *bool `json:"forwarded,omitempty"`

	// Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
	Important *bool `json:"important,omitempty"`

	// Where people join. A link of `calls.link` opens a WhatsApp call.
	JoinLink *string `json:"join_link,omitempty"`

	// Mention everyone in the group without listing them.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention. Write `@` and their number in the text where the name should appear.
	Mentions []Address `json:"mentions,omitempty"`

	// Your own data about this message. It comes back with the message and in its webhooks.
	Metadata any `json:"metadata,omitempty"`

	// What the event is called.
	Name string `json:"name"`

	// Where it is.
	Place *Place `json:"place,omitempty"`

	// The id of the message this one answers.
	ReplyTo *string `json:"reply_to,omitempty"`

	// Unix time in seconds to send the message at. It is sent at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// Unix time in seconds.
	StartsAt int64 `json:"starts_at"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To Destination `json:"to"`

	// Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// MessagesSendFlow is what Messages.SendFlow takes.
type MessagesSendFlow struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Send it at once, also outside the sending hours of this device. For a login code, for example.
	AnyHour *bool `json:"any_hour,omitempty"`

	// The text on the button that opens the form.
	Button string `json:"button"`

	// A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
	ByPerson *bool `json:"by_person,omitempty"`

	// What the first screen gets to show.
	Data any `json:"data,omitempty"`

	// The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	// Send a flow that is not published yet, to try it.
	Draft *bool `json:"draft,omitempty"`

	// The id of the flow, or its name.
	Flow string `json:"flow"`

	// A small grey line at the end.
	Footer *string `json:"footer,omitempty"`

	// Show the message as forwarded.
	Forwarded *bool `json:"forwarded,omitempty"`

	// Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
	Important *bool `json:"important,omitempty"`

	// Mention everyone in the group without listing them.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention. Write `@` and their number in the text where the name should appear.
	Mentions []Address `json:"mentions,omitempty"`

	// Your own data about this message. It comes back with the message and in its webhooks.
	Metadata any `json:"metadata,omitempty"`

	// The id of the message this one answers.
	ReplyTo *string `json:"reply_to,omitempty"`

	// The first screen. Without it, the endpoint of the flow is asked.
	Screen *string `json:"screen,omitempty"`

	// Unix time in seconds to send the message at. It is sent at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// The words above the buttons, the cards or the list.
	Text string `json:"text"`

	// A bold line above the text.
	Title *string `json:"title,omitempty"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To Destination `json:"to"`

	// Your own word for this one form. It comes back with the answers.
	Token *string `json:"token,omitempty"`

	// Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// MessagesSendGif is what Messages.SendGif takes.
type MessagesSendGif struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Send it at once, also outside the sending hours of this device. For a login code, for example.
	AnyHour *bool `json:"any_hour,omitempty"`

	// A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
	ByPerson *bool `json:"by_person,omitempty"`

	// The words under the file. The marks for bold and italic work here too.
	Caption *string `json:"caption,omitempty"`

	// The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	File Media `json:"file"`

	// Show the message as forwarded.
	Forwarded *bool `json:"forwarded,omitempty"`

	// Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
	Important *bool `json:"important,omitempty"`

	// Mention everyone in the group without listing them.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention. Write `@` and their number in the text where the name should appear.
	Mentions []Address `json:"mentions,omitempty"`

	// Your own data about this message. It comes back with the message and in its webhooks.
	Metadata any `json:"metadata,omitempty"`

	// The id of the message this one answers.
	ReplyTo *string `json:"reply_to,omitempty"`

	// Unix time in seconds to send the message at. It is sent at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To Destination `json:"to"`

	// Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// MessagesSendGroupInvite is what Messages.SendGroupInvite takes.
type MessagesSendGroupInvite struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Send it at once, also outside the sending hours of this device. For a login code, for example.
	AnyHour *bool `json:"any_hour,omitempty"`

	// A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
	ByPerson *bool `json:"by_person,omitempty"`

	// The words under the invitation.
	Caption *string `json:"caption,omitempty"`

	// The code at the end of the invite link, or the one a group operation returned for this person.
	Code string `json:"code"`

	// The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	// When the invitation ends, in Unix seconds.
	ExpiresAt *int64 `json:"expires_at,omitempty"`

	// Show the message as forwarded.
	Forwarded *bool `json:"forwarded,omitempty"`

	Group Address `json:"group"`

	// Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
	Important *bool `json:"important,omitempty"`

	// Mention everyone in the group without listing them.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention. Write `@` and their number in the text where the name should appear.
	Mentions []Address `json:"mentions,omitempty"`

	// Your own data about this message. It comes back with the message and in its webhooks.
	Metadata any `json:"metadata,omitempty"`

	// The name of the group, shown on the invitation.
	Name string `json:"name"`

	// The id of the message this one answers.
	ReplyTo *string `json:"reply_to,omitempty"`

	// Unix time in seconds to send the message at. It is sent at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To Destination `json:"to"`

	// Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// MessagesSendImage is what Messages.SendImage takes.
type MessagesSendImage struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Send it at once, also outside the sending hours of this device. For a login code, for example.
	AnyHour *bool `json:"any_hour,omitempty"`

	// A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
	ByPerson *bool `json:"by_person,omitempty"`

	// The words under the file. The marks for bold and italic work here too.
	Caption *string `json:"caption,omitempty"`

	// Shrink it to 1600 pixels first, like the phone app does.
	Compress *bool `json:"compress,omitempty"`

	// The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	File Media `json:"file"`

	// Show the message as forwarded.
	Forwarded *bool `json:"forwarded,omitempty"`

	// Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
	Important *bool `json:"important,omitempty"`

	// Mention everyone in the group without listing them.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention. Write `@` and their number in the text where the name should appear.
	Mentions []Address `json:"mentions,omitempty"`

	// Your own data about this message. It comes back with the message and in its webhooks.
	Metadata any `json:"metadata,omitempty"`

	// The id of the message this one answers.
	ReplyTo *string `json:"reply_to,omitempty"`

	// Unix time in seconds to send the message at. It is sent at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To Destination `json:"to"`

	// Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// It opens once and is gone.
	ViewOnce *bool `json:"view_once,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// MessagesSendInvoice is what Messages.SendInvoice takes.
type MessagesSendInvoice struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Send it at once, also outside the sending hours of this device. For a login code, for example.
	AnyHour *bool `json:"any_hour,omitempty"`

	// A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
	ByPerson *bool `json:"by_person,omitempty"`

	// The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	File Media `json:"file"`

	// Show the message as forwarded.
	Forwarded *bool `json:"forwarded,omitempty"`

	// Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
	Important *bool `json:"important,omitempty"`

	// Mention everyone in the group without listing them.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention. Write `@` and their number in the text where the name should appear.
	Mentions []Address `json:"mentions,omitempty"`

	// Your own data about this message. It comes back with the message and in its webhooks.
	Metadata any `json:"metadata,omitempty"`

	// A line that goes with it.
	Note *string `json:"note,omitempty"`

	// The id of the message this one answers.
	ReplyTo *string `json:"reply_to,omitempty"`

	// Unix time in seconds to send the message at. It is sent at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To Destination `json:"to"`

	// Your own number of the invoice.
	Token *string `json:"token,omitempty"`

	// Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// MessagesSendLink is what Messages.SendLink takes.
type MessagesSendLink struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Send it at once, also outside the sending hours of this device. For a login code, for example.
	AnyHour *bool `json:"any_hour,omitempty"`

	// A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
	ByPerson *bool `json:"by_person,omitempty"`

	// The line under the title of the preview.
	Description *string `json:"description,omitempty"`

	// The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	// Show the message as forwarded.
	Forwarded *bool `json:"forwarded,omitempty"`

	// Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
	Important *bool `json:"important,omitempty"`

	// Mention everyone in the group without listing them.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention. Write `@` and their number in the text where the name should appear.
	Mentions []Address `json:"mentions,omitempty"`

	// Your own data about this message. It comes back with the message and in its webhooks.
	Metadata any `json:"metadata,omitempty"`

	Picture *Media `json:"picture,omitempty"`

	// The id of the message this one answers.
	ReplyTo *string `json:"reply_to,omitempty"`

	// Unix time in seconds to send the message at. It is sent at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// Text above the link.
	Text *string `json:"text,omitempty"`

	// The title of the preview. Without it the page is asked for one.
	Title *string `json:"title,omitempty"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To Destination `json:"to"`

	// Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// The address, with `https://`.
	URL string `json:"url"`

	// Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// MessagesSendList is what Messages.SendList takes.
type MessagesSendList struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Send it at once, also outside the sending hours of this device. For a login code, for example.
	AnyHour *bool `json:"any_hour,omitempty"`

	// The text on the button that opens the list.
	Button string `json:"button"`

	// A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
	ByPerson *bool `json:"by_person,omitempty"`

	// The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	// A small grey line at the end.
	Footer *string `json:"footer,omitempty"`

	// Show the message as forwarded.
	Forwarded *bool `json:"forwarded,omitempty"`

	// Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
	Important *bool `json:"important,omitempty"`

	// Mention everyone in the group without listing them.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention. Write `@` and their number in the text where the name should appear.
	Mentions []Address `json:"mentions,omitempty"`

	// Your own data about this message. It comes back with the message and in its webhooks.
	Metadata any `json:"metadata,omitempty"`

	// The id of the message this one answers.
	ReplyTo *string `json:"reply_to,omitempty"`

	// 1 to 10 parts of the list, with 10 rows in all.
	Sections []ListSection `json:"sections"`

	// Unix time in seconds to send the message at. It is sent at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// The words above the buttons, the cards or the list.
	Text string `json:"text"`

	// A bold line above the text.
	Title *string `json:"title,omitempty"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To Destination `json:"to"`

	// Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// MessagesSendLiveLocation is what Messages.SendLiveLocation takes.
type MessagesSendLiveLocation struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// How exact the place is.
	AccuracyMeters *int64 `json:"accuracy_meters,omitempty"`

	// Send it at once, also outside the sending hours of this device. For a login code, for example.
	AnyHour *bool `json:"any_hour,omitempty"`

	// A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
	ByPerson *bool `json:"by_person,omitempty"`

	// The words under the map.
	Caption *string `json:"caption,omitempty"`

	// The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	// Show the message as forwarded.
	Forwarded *bool `json:"forwarded,omitempty"`

	// Direction in degrees from north.
	Heading *int64 `json:"heading,omitempty"`

	// Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
	Important *bool `json:"important,omitempty"`

	// Degrees north, below zero for south.
	Latitude float64 `json:"latitude"`

	// Degrees east, below zero for west.
	Longitude float64 `json:"longitude"`

	// Mention everyone in the group without listing them.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention. Write `@` and their number in the text where the name should appear.
	Mentions []Address `json:"mentions,omitempty"`

	// Your own data about this message. It comes back with the message and in its webhooks.
	Metadata any `json:"metadata,omitempty"`

	// Shown on the message in place of the map.
	Picture *Media `json:"picture,omitempty"`

	// The id of the message this one answers.
	ReplyTo *string `json:"reply_to,omitempty"`

	// Unix time in seconds to send the message at. It is sent at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// Counts up with every update of the same live location.
	Sequence *int64 `json:"sequence,omitempty"`

	// Meters per second.
	Speed *float64 `json:"speed,omitempty"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To Destination `json:"to"`

	// Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// MessagesSendLocation is what Messages.SendLocation takes.
type MessagesSendLocation struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The street and town, shown under the name of the place.
	Address *string `json:"address,omitempty"`

	// Send it at once, also outside the sending hours of this device. For a login code, for example.
	AnyHour *bool `json:"any_hour,omitempty"`

	// A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
	ByPerson *bool `json:"by_person,omitempty"`

	// The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	// Show the message as forwarded.
	Forwarded *bool `json:"forwarded,omitempty"`

	// Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
	Important *bool `json:"important,omitempty"`

	// Degrees north, below zero for south.
	Latitude float64 `json:"latitude"`

	// Degrees east, below zero for west.
	Longitude float64 `json:"longitude"`

	// Mention everyone in the group without listing them.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention. Write `@` and their number in the text where the name should appear.
	Mentions []Address `json:"mentions,omitempty"`

	// Your own data about this message. It comes back with the message and in its webhooks.
	Metadata any `json:"metadata,omitempty"`

	// The name of the place, shown above its address.
	Name *string `json:"name,omitempty"`

	// Shown on the message in place of the map.
	Picture *Media `json:"picture,omitempty"`

	// The id of the message this one answers.
	ReplyTo *string `json:"reply_to,omitempty"`

	// Unix time in seconds to send the message at. It is sent at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To Destination `json:"to"`

	// Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// A page about the place.
	URL *string `json:"url,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// MessagesSendOrder is what Messages.SendOrder takes.
type MessagesSendOrder struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Send it at once, also outside the sending hours of this device. For a login code, for example.
	AnyHour *bool `json:"any_hour,omitempty"`

	// A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
	ByPerson *bool `json:"by_person,omitempty"`

	// Three letters, such as `USD` or `EUR`.
	Currency *string `json:"currency,omitempty"`

	// The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	// Show the message as forwarded.
	Forwarded *bool `json:"forwarded,omitempty"`

	// Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
	Important *bool `json:"important,omitempty"`

	// How many products.
	Items *int64 `json:"items,omitempty"`

	// Mention everyone in the group without listing them.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention. Write `@` and their number in the text where the name should appear.
	Mentions []Address `json:"mentions,omitempty"`

	// Your own data about this message. It comes back with the message and in its webhooks.
	Metadata any `json:"metadata,omitempty"`

	// The id of the order.
	Order string `json:"order"`

	// The id of the message this one answers.
	ReplyTo *string `json:"reply_to,omitempty"`

	// The business that sells them.
	Seller *string `json:"seller,omitempty"`

	// Unix time in seconds to send the message at. It is sent at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// The words above the buttons, the cards or the list.
	Text *string `json:"text,omitempty"`

	// A bold line above the text.
	Title *string `json:"title,omitempty"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To Destination `json:"to"`

	// Opens the order. WhatsApp makes it together with the id.
	Token string `json:"token"`

	// The total times 1000.
	Total1000 *int64 `json:"total_1000,omitempty"`

	// Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// MessagesSendOrderStatus is what Messages.SendOrderStatus takes.
type MessagesSendOrderStatus struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Send it at once, also outside the sending hours of this device. For a login code, for example.
	AnyHour *bool `json:"any_hour,omitempty"`

	// A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
	ByPerson *bool `json:"by_person,omitempty"`

	// The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	// A small grey line at the end.
	Footer *string `json:"footer,omitempty"`

	// Show the message as forwarded.
	Forwarded *bool `json:"forwarded,omitempty"`

	// Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
	Important *bool `json:"important,omitempty"`

	// Mention everyone in the group without listing them.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention. Write `@` and their number in the text where the name should appear.
	Mentions []Address `json:"mentions,omitempty"`

	// Your own data about this message. It comes back with the message and in its webhooks.
	Metadata any `json:"metadata,omitempty"`

	// Why, such as the reason it was cancelled.
	Note *string `json:"note,omitempty"`

	// The `reference` of the bill.
	Reference string `json:"reference"`

	// The id of the message this one answers.
	ReplyTo *string `json:"reply_to,omitempty"`

	// Unix time in seconds to send the message at. It is sent at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	Status OrderStep `json:"status"`

	// The words above the buttons, the cards or the list.
	Text string `json:"text"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To Destination `json:"to"`

	// Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// MessagesSendPoll is what Messages.SendPoll takes.
type MessagesSendPoll struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Send it at once, also outside the sending hours of this device. For a login code, for example.
	AnyHour *bool `json:"any_hour,omitempty"`

	// A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
	ByPerson *bool `json:"by_person,omitempty"`

	// How many answers one person may pick. One when left out.
	Choices *int64 `json:"choices,omitempty"`

	// The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	// When the voting ends, in seconds since 1970. A vote after it does not count.
	EndsAt *int64 `json:"ends_at,omitempty"`

	// Show the message as forwarded.
	Forwarded *bool `json:"forwarded,omitempty"`

	// The people in the chat do not see who voted for what. You still do.
	HiddenVoters *bool `json:"hidden_voters,omitempty"`

	// Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
	Important *bool `json:"important,omitempty"`

	// Mention everyone in the group without listing them.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention. Write `@` and their number in the text where the name should appear.
	Mentions []Address `json:"mentions,omitempty"`

	// Your own data about this message. It comes back with the message and in its webhooks.
	Metadata any `json:"metadata,omitempty"`

	// 2 to 12 answers.
	Options []string `json:"options"`

	// What you ask.
	Question string `json:"question"`

	// The id of the message this one answers.
	ReplyTo *string `json:"reply_to,omitempty"`

	// Unix time in seconds to send the message at. It is sent at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To Destination `json:"to"`

	// Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// MessagesSendProduct is what Messages.SendProduct takes.
type MessagesSendProduct struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Send it at once, also outside the sending hours of this device. For a login code, for example.
	AnyHour *bool `json:"any_hour,omitempty"`

	// A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
	ByPerson *bool `json:"by_person,omitempty"`

	// Three letters, such as `USD`.
	Currency *string `json:"currency,omitempty"`

	// The words under the name of the product.
	Description *string `json:"description,omitempty"`

	// The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	File *Media `json:"file,omitempty"`

	// A small grey line at the end.
	Footer *string `json:"footer,omitempty"`

	// Show the message as forwarded.
	Forwarded *bool `json:"forwarded,omitempty"`

	// Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
	Important *bool `json:"important,omitempty"`

	// Mention everyone in the group without listing them.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention. Write `@` and their number in the text where the name should appear.
	Mentions []Address `json:"mentions,omitempty"`

	// Your own data about this message. It comes back with the message and in its webhooks.
	Metadata any `json:"metadata,omitempty"`

	// The business that owns the catalog.
	Owner Address `json:"owner"`

	// The price in the currency, such as `125000` or `9.95`.
	Price *float64 `json:"price,omitempty"`

	// The id of the product in your catalog.
	ProductID string `json:"product_id"`

	// The id of the message this one answers.
	ReplyTo *string `json:"reply_to,omitempty"`

	// Lower than the price, which is then shown crossed out.
	SalePrice *float64 `json:"sale_price,omitempty"`

	// Unix time in seconds to send the message at. It is sent at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// The words under the product.
	Text *string `json:"text,omitempty"`

	// The name of the product.
	Title string `json:"title"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To Destination `json:"to"`

	// Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// A page about the product.
	URL *string `json:"url,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// MessagesSendProducts is what Messages.SendProducts takes.
type MessagesSendProducts struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Send it at once, also outside the sending hours of this device. For a login code, for example.
	AnyHour *bool `json:"any_hour,omitempty"`

	// The text on the button that opens the list.
	Button string `json:"button"`

	// A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
	ByPerson *bool `json:"by_person,omitempty"`

	// The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	// A small grey line at the end.
	Footer *string `json:"footer,omitempty"`

	// Show the message as forwarded.
	Forwarded *bool `json:"forwarded,omitempty"`

	// Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
	Important *bool `json:"important,omitempty"`

	// Mention everyone in the group without listing them.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention. Write `@` and their number in the text where the name should appear.
	Mentions []Address `json:"mentions,omitempty"`

	// Your own data about this message. It comes back with the message and in its webhooks.
	Metadata any `json:"metadata,omitempty"`

	// The business that owns the catalog.
	Owner Address `json:"owner"`

	// The id of the message this one answers.
	ReplyTo *string `json:"reply_to,omitempty"`

	// At most 30 products in all. The picture of the first one is on the message.
	Sections []ProductGroup `json:"sections"`

	// Unix time in seconds to send the message at. It is sent at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// The words above the buttons, the cards or the list.
	Text string `json:"text"`

	// A bold line above the text.
	Title *string `json:"title,omitempty"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To Destination `json:"to"`

	// Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// MessagesSendQuiz is what Messages.SendQuiz takes.
type MessagesSendQuiz struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Send it at once, also outside the sending hours of this device. For a login code, for example.
	AnyHour *bool `json:"any_hour,omitempty"`

	// A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
	ByPerson *bool `json:"by_person,omitempty"`

	// The right answer, written exactly like in `options`.
	Correct string `json:"correct"`

	// The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	// Show the message as forwarded.
	Forwarded *bool `json:"forwarded,omitempty"`

	// Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
	Important *bool `json:"important,omitempty"`

	// Mention everyone in the group without listing them.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention. Write `@` and their number in the text where the name should appear.
	Mentions []Address `json:"mentions,omitempty"`

	// Your own data about this message. It comes back with the message and in its webhooks.
	Metadata any `json:"metadata,omitempty"`

	// The answers people choose from, 2 to 12.
	Options []string `json:"options"`

	// What you ask.
	Question string `json:"question"`

	// The id of the message this one answers.
	ReplyTo *string `json:"reply_to,omitempty"`

	// Unix time in seconds to send the message at. It is sent at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To Destination `json:"to"`

	// Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// MessagesSendRaw is what Messages.SendRaw takes.
type MessagesSendRaw struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Send it at once, also outside the sending hours of this device. For a login code, for example.
	AnyHour *bool `json:"any_hour,omitempty"`

	// A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
	ByPerson *bool `json:"by_person,omitempty"`

	// The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	// Show the message as forwarded.
	Forwarded *bool `json:"forwarded,omitempty"`

	// Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
	Important *bool `json:"important,omitempty"`

	// Mention everyone in the group without listing them.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention. Write `@` and their number in the text where the name should appear.
	Mentions []Address `json:"mentions,omitempty"`

	// Such as `{"extendedTextMessage": {"text": "Hello"}}`. Bytes are base64. It goes out as it is, without mentions or an answer added.
	Message any `json:"message"`

	// Your own data about this message. It comes back with the message and in its webhooks.
	Metadata any `json:"metadata,omitempty"`

	// The id of the message this one answers.
	ReplyTo *string `json:"reply_to,omitempty"`

	// Unix time in seconds to send the message at. It is sent at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To Destination `json:"to"`

	// Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// MessagesSendSticker is what Messages.SendSticker takes.
type MessagesSendSticker struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Send it at once, also outside the sending hours of this device. For a login code, for example.
	AnyHour *bool `json:"any_hour,omitempty"`

	// A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
	ByPerson *bool `json:"by_person,omitempty"`

	// The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	File Media `json:"file"`

	// Show the message as forwarded.
	Forwarded *bool `json:"forwarded,omitempty"`

	// Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
	Important *bool `json:"important,omitempty"`

	// Mention everyone in the group without listing them.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention. Write `@` and their number in the text where the name should appear.
	Mentions []Address `json:"mentions,omitempty"`

	// Your own data about this message. It comes back with the message and in its webhooks.
	Metadata any `json:"metadata,omitempty"`

	// The id of the message this one answers.
	ReplyTo *string `json:"reply_to,omitempty"`

	// Unix time in seconds to send the message at. It is sent at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To Destination `json:"to"`

	// Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// MessagesSendTemplate is what Messages.SendTemplate takes.
type MessagesSendTemplate struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Send it at once, also outside the sending hours of this device. For a login code, for example.
	AnyHour *bool `json:"any_hour,omitempty"`

	// A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
	ByPerson *bool `json:"by_person,omitempty"`

	// What fills the blanks, in Meta's own form: `[{"type": "body", "parameters": [{"type": "text", "text": "Ben"}]}]`.
	Components []any `json:"components,omitempty"`

	// The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	// Show the message as forwarded.
	Forwarded *bool `json:"forwarded,omitempty"`

	// Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
	Important *bool `json:"important,omitempty"`

	// The language of the template as Meta writes it, such as `id` or `en_US`.
	Language string `json:"language"`

	// Mention everyone in the group without listing them.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention. Write `@` and their number in the text where the name should appear.
	Mentions []Address `json:"mentions,omitempty"`

	// Your own data about this message. It comes back with the message and in its webhooks.
	Metadata any `json:"metadata,omitempty"`

	// The name of the template, from `cloud.templates`.
	Name string `json:"name"`

	// The id of the message this one answers.
	ReplyTo *string `json:"reply_to,omitempty"`

	// Unix time in seconds to send the message at. It is sent at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To Destination `json:"to"`

	// Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// MessagesSendText is what Messages.SendText takes.
type MessagesSendText struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Send it at once, also outside the sending hours of this device. For a login code, for example.
	AnyHour *bool `json:"any_hour,omitempty"`

	// A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
	ByPerson *bool `json:"by_person,omitempty"`

	// The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	// Show the message as forwarded.
	Forwarded *bool `json:"forwarded,omitempty"`

	// Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
	Important *bool `json:"important,omitempty"`

	// Show a preview of the first link in the text.
	LinkPreview *bool `json:"link_preview,omitempty"`

	// Mention everyone in the group without listing them.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention. Write `@` and their number in the text where the name should appear.
	Mentions []Address `json:"mentions,omitempty"`

	// Your own data about this message. It comes back with the message and in its webhooks.
	Metadata any `json:"metadata,omitempty"`

	// The id of the message this one answers.
	ReplyTo *string `json:"reply_to,omitempty"`

	// Unix time in seconds to send the message at. It is sent at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// The words. `*bold*`, `_italic_`, `~struck~` and `` `code` `` work as in the app.
	Text string `json:"text"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To Destination `json:"to"`

	// Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// MessagesSendVideo is what Messages.SendVideo takes.
type MessagesSendVideo struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Send it at once, also outside the sending hours of this device. For a login code, for example.
	AnyHour *bool `json:"any_hour,omitempty"`

	// A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
	ByPerson *bool `json:"by_person,omitempty"`

	// The words under the file. The marks for bold and italic work here too.
	Caption *string `json:"caption,omitempty"`

	// Shrink it to 1280 pixels first, like the phone app does.
	Compress *bool `json:"compress,omitempty"`

	// The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	File Media `json:"file"`

	// Show the message as forwarded.
	Forwarded *bool `json:"forwarded,omitempty"`

	// Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
	Important *bool `json:"important,omitempty"`

	// Mention everyone in the group without listing them.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention. Write `@` and their number in the text where the name should appear.
	Mentions []Address `json:"mentions,omitempty"`

	// Your own data about this message. It comes back with the message and in its webhooks.
	Metadata any `json:"metadata,omitempty"`

	// The id of the message this one answers.
	ReplyTo *string `json:"reply_to,omitempty"`

	// Unix time in seconds to send the message at. It is sent at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To Destination `json:"to"`

	// Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// It opens once and is gone.
	ViewOnce *bool `json:"view_once,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// MessagesSendVideoNote is what Messages.SendVideoNote takes.
type MessagesSendVideoNote struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Send it at once, also outside the sending hours of this device. For a login code, for example.
	AnyHour *bool `json:"any_hour,omitempty"`

	// A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
	ByPerson *bool `json:"by_person,omitempty"`

	// The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	File Media `json:"file"`

	// Show the message as forwarded.
	Forwarded *bool `json:"forwarded,omitempty"`

	// Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
	Important *bool `json:"important,omitempty"`

	// Mention everyone in the group without listing them.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention. Write `@` and their number in the text where the name should appear.
	Mentions []Address `json:"mentions,omitempty"`

	// Your own data about this message. It comes back with the message and in its webhooks.
	Metadata any `json:"metadata,omitempty"`

	// The id of the message this one answers.
	ReplyTo *string `json:"reply_to,omitempty"`

	// Unix time in seconds to send the message at. It is sent at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To Destination `json:"to"`

	// Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// MessagesSendVoice is what Messages.SendVoice takes.
type MessagesSendVoice struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Send it at once, also outside the sending hours of this device. For a login code, for example.
	AnyHour *bool `json:"any_hour,omitempty"`

	// A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
	ByPerson *bool `json:"by_person,omitempty"`

	// The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
	DisappearingSeconds *int64 `json:"disappearing_seconds,omitempty"`

	File Media `json:"file"`

	// Show the message as forwarded.
	Forwarded *bool `json:"forwarded,omitempty"`

	// Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
	ID *string `json:"id,omitempty"`

	// This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
	Important *bool `json:"important,omitempty"`

	// Mention everyone in the group without listing them.
	MentionAll *bool `json:"mention_all,omitempty"`

	// People to mention. Write `@` and their number in the text where the name should appear.
	Mentions []Address `json:"mentions,omitempty"`

	// Your own data about this message. It comes back with the message and in its webhooks.
	Metadata any `json:"metadata,omitempty"`

	// The id of the message this one answers.
	ReplyTo *string `json:"reply_to,omitempty"`

	// Unix time in seconds to send the message at. It is sent at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// Phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To Destination `json:"to"`

	// Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// It opens once and is gone.
	ViewOnce *bool `json:"view_once,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// MessagesStar is what Messages.Star takes.
type MessagesStar struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the message, from the answer to sending it or from an event.
	ID string `json:"id"`
}

// MessagesStory is what Messages.Story takes.
type MessagesStory struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the message, from the answer to sending it or from an event.
	ID string `json:"id"`
}

// MessagesUnpin is what Messages.Unpin takes.
type MessagesUnpin struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the message, from the answer to sending it or from an event.
	ID string `json:"id"`
}

// MessagesUnreact is what Messages.Unreact takes.
type MessagesUnreact struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the message, from the answer to sending it or from an event.
	ID string `json:"id"`
}

// MessagesUnstar is what Messages.Unstar takes.
type MessagesUnstar struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the message, from the answer to sending it or from an event.
	ID string `json:"id"`
}

// MessagesVote is what Messages.Vote takes.
type MessagesVote struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the message, from the answer to sending it or from an event.
	ID string `json:"id"`

	// The answers, written exactly like in the poll. None takes the vote back.
	Options []string `json:"options"`
}

// MessagesVotes is what Messages.Votes takes.
type MessagesVotes struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the message, from the answer to sending it or from an event.
	ID string `json:"id"`
}

// MessagesWords is what Messages.Words takes.
type MessagesWords struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the message, from the answer to sending it or from an event.
	ID string `json:"id"`

	// The language that is spoken, such as `id`. Found by itself when left out.
	Language *string `json:"language,omitempty"`
}

// OptOutsAdd is what OptOuts.Add takes.
type OptOutsAdd struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Contact string `json:"contact"`
}

// OptOutsList is what OptOuts.List takes.
type OptOutsList struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`
}

// OptOutsRemove is what OptOuts.Remove takes.
type OptOutsRemove struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	Contact string `json:"contact"`
}

// PluginsDelete is what Plugins.Delete takes.
type PluginsDelete struct {
	// The id of the plugin, from `plugins.list`.
	ID string `json:"id"`
}

// PluginsGet is what Plugins.Get takes.
type PluginsGet struct {
	// The id of the plugin, from `plugins.list`.
	ID string `json:"id"`
}

// PluginsInstall is what Plugins.Install takes.
type PluginsInstall = InstallPlugin

// PluginsLog is what Plugins.Log takes.
type PluginsLog struct {
	// The id of the plugin, from `plugins.list`.
	ID string `json:"id"`
}

// PluginsUpdate is what Plugins.Update takes.
type PluginsUpdate struct {
	// The id of the plugin, from `plugins.list`.
	ID string `json:"id"`

	// The only device it hears and uses. `*` for all of them.
	Device *string `json:"device,omitempty"`

	// The webhook stays and gets nothing.
	Paused *bool `json:"paused,omitempty"`

	// What it may do from now on. Left out, this stays as it is.
	Permissions []string `json:"permissions,omitempty"`

	// Only the settings you send change. `null` takes one away.
	Settings map[string]any `json:"settings,omitempty"`
}

// PrivacyChange is what Privacy.Change takes.
type PrivacyChange struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// What it is about, such as the last time online or the picture. One of last_seen, online, picture, about, group_add, read_receipts, calls, messages, stickers, defense.
	Setting string `json:"setting"`

	// Who may see it. One of everyone, contacts, nobody, contacts_except, chosen_contacts, chosen_list, same_as_last_seen, known, off, on.
	Value string `json:"value"`
}

// PrivacyGet is what Privacy.Get takes.
type PrivacyGet struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`
}

// PrivacyLinkPreviews2 is what Privacy.LinkPreviews takes.
type PrivacyLinkPreviews2 struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// `true` makes previews, `false` stops them.
	On bool `json:"on"`
}

// PrivacyNewChatsDisappear is what Privacy.NewChatsDisappear takes.
type PrivacyNewChatsDisappear struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// 0, 86400, 604800 or 7776000.
	Seconds int64 `json:"seconds"`
}

// ProfileDevices is what Profile.Devices takes.
type ProfileDevices struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`
}

// ProfilePresence2 is what Profile.Presence takes.
type ProfilePresence2 struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Whether people see this number as online.
	Presence Presence `json:"presence"`
}

// ProfileRemoveNote is what Profile.RemoveNote takes.
type ProfileRemoveNote struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`
}

// ProfileRemovePicture is what Profile.RemovePicture takes.
type ProfileRemovePicture struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`
}

// ProfileSetAbout2 is what Profile.SetAbout takes.
type ProfileSetAbout2 struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The line under the name. Empty takes it away.
	About *string `json:"about,omitempty"`
}

// ProfileSetName2 is what Profile.SetName takes.
type ProfileSetName2 struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The name people see who have not saved this number.
	Name string `json:"name"`
}

// ProfileSetNote2 is what Profile.SetNote takes.
type ProfileSetNote2 struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// One emoji beside the note.
	Emoji *string `json:"emoji,omitempty"`

	// How long the note stays. Without it, until you remove it.
	EndsAfterSeconds *int64 `json:"ends_after_seconds,omitempty"`

	// The note people see at the picture of this number.
	Text string `json:"text"`
}

// ProfileSetPicture2 is what Profile.SetPicture takes.
type ProfileSetPicture2 struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	Picture Media `json:"picture"`
}

// ProxiesAdd is what Proxies.Add takes.
type ProxiesAdd = AddProxy

// ProxiesChange is what Proxies.Change takes.
type ProxiesChange struct {
	// The id of the proxy, from `proxies.list`.
	Proxy string `json:"proxy"`

	// The new address. The numbers of the old one move here.
	Address string `json:"address"`

	// So many numbers go through it at most. Left out, there is no limit.
	Most *int64 `json:"most,omitempty"`
}

// ProxiesRemove is what Proxies.Remove takes.
type ProxiesRemove struct {
	// The id of the proxy, from `proxies.list`.
	Proxy string `json:"proxy"`
}

// ProxiesTest is what Proxies.Test takes.
type ProxiesTest struct {
	// The id of the proxy, from `proxies.list`.
	Proxy string `json:"proxy"`
}

// QuickRepliesDelete is what QuickReplies.Delete takes.
type QuickRepliesDelete struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the quick reply, from `quick_replies.list`.
	ID string `json:"id"`
}

// QuickRepliesSave is what QuickReplies.Save takes.
type QuickRepliesSave struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the quick reply, from `quick_replies.list`.
	ID string `json:"id"`

	// Other words that find it in the app.
	Keywords []string `json:"keywords,omitempty"`

	// The words it writes.
	Message string `json:"message"`

	// What you type after `/`.
	Shortcut string `json:"shortcut"`
}

// RelayConnect is what Relay.Connect takes.
type RelayConnect struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Where your program reaches this gateway, such as `https://wavepost.example.com`. It stands in front of the links to files.
	Gateway *string `json:"gateway,omitempty"`

	// The name of the device as others see it.
	Name *string `json:"name,omitempty"`

	// The phone number that this device stands for, with country code.
	Number Address `json:"number"`

	// Signs every request in the header `X-Hub-Signature-256`, as webhooks are signed. WavePost makes one when you give none.
	Secret *string `json:"secret,omitempty"`

	// Where your program takes messages. Each one arrives as a POST with a JSON body.
	URL string `json:"url"`
}

// RelayDisconnect is what Relay.Disconnect takes.
type RelayDisconnect struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`
}

// RelayGet is what Relay.Get takes.
type RelayGet struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`
}

// RelayReceive is what Relay.Receive takes.
type RelayReceive struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// When it was written, in unix seconds. Now when left out.
	At *int64 `json:"at,omitempty"`

	// What it says, in the form that messages have everywhere here, such as `{"type": "text", "text": "Hi"}`.
	Content Content `json:"content"`

	// Who wrote it: a phone number with country code.
	From Address `json:"from"`

	// The address of the group it was written in. Left out for a message to this device alone.
	Group *Address `json:"group,omitempty"`

	// Your own id of the message, up to 128 characters. The same id is taken once, so you can safely send it again.
	ID *string `json:"id,omitempty"`

	// The name of the person who wrote it.
	Name *string `json:"name,omitempty"`

	// The id of the message it answers.
	ReplyTo *string `json:"reply_to,omitempty"`
}

// RelayStatus2 is what Relay.Status takes.
type RelayStatus2 struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// When it happened, in unix seconds. Now when left out.
	At *int64 `json:"at,omitempty"`

	// Who got or read it. Needed for a message in a group.
	From *Address `json:"from,omitempty"`

	// The ids that WavePost gave with the messages, up to 100.
	Ids []string `json:"ids"`

	// Why a message failed, in a sentence.
	Reason *string `json:"reason,omitempty"`

	// What became of them.
	State RelayState `json:"state"`
}

// RulesCreate is what Rules.Create takes.
type RulesCreate struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Where the rule counts: `direct` for chats with one person, `groups` or `everywhere`.
	Chats *Where `json:"chats,omitempty"`

	// The same person sets this rule off once in this time. 60 when left out, so two robots cannot chat for ever.
	CooldownSeconds *int64 `json:"cooldown_seconds,omitempty"`

	// Only the first message a person ever sends, for a welcome.
	FirstOnly *bool `json:"first_only,omitempty"`

	// Start this follow-up for the person. Nothing changes for somebody who is in the middle of it.
	FollowUp *string `json:"follow_up,omitempty"`

	ForwardTo *Address `json:"forward_to,omitempty"`

	// Only messages from these people.
	From []Address `json:"from,omitempty"`

	// Try the rules after this one too.
	GoOn *bool `json:"go_on,omitempty"`

	Hours *Hours `json:"hours,omitempty"`

	// Only messages of these kinds, such as `voice` or `image`. Every kind when left out.
	Kinds []string `json:"kinds,omitempty"`

	// Put this label on the chat.
	Label *string `json:"label,omitempty"`

	// The message is marked as read.
	MarkRead *bool `json:"mark_read,omitempty"`

	// `contains` one of the words, is `exact` one of them, `starts_with` one, or fits a `pattern`, a regular expression.
	Match *Match `json:"match,omitempty"`

	// So many automatic answers one chat gets in an hour, and three times as many in a day. After that the rule is quiet there, because another robot is probably answering it. 20 when left out, 0 means no limit.
	MostAnswersPerHour *int64 `json:"most_answers_per_hour,omitempty"`

	// What you call the rule in lists.
	Name *string `json:"name,omitempty"`

	// The rule stays and does nothing.
	Paused *bool `json:"paused,omitempty"`

	// Quote the message in the reply.
	Quote *bool `json:"quote,omitempty"`

	// An emoji the message gets.
	React *string `json:"react,omitempty"`

	// `{{name}}`, `{{phone}}` and `{{text}}` are filled in.
	Reply *Content `json:"reply,omitempty"`

	// Show "typing" for this long before the reply. At most 30.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// Upper and lower case count as the same. Empty means every message.
	Words []string `json:"words,omitempty"`
}

// RulesDelete is what Rules.Delete takes.
type RulesDelete struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the rule, from `rules.list`.
	ID string `json:"id"`
}

// RulesGet is what Rules.Get takes.
type RulesGet struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the rule, from `rules.list`.
	ID string `json:"id"`
}

// RulesList is what Rules.List takes.
type RulesList struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`
}

// RulesTest is what Rules.Test takes.
type RulesTest struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// As if it was written in a group.
	Group *bool `json:"group,omitempty"`

	// What somebody would write.
	Text string `json:"text"`
}

// RulesUpdate is what Rules.Update takes.
type RulesUpdate struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	ID string `json:"id"`

	// Where the rule counts: `direct` for chats with one person, `groups` or `everywhere`. One of direct, groups, everywhere.
	Chats *string `json:"chats,omitempty"`

	// The same person sets this rule off once in this time. 60 when left out, so two robots cannot chat for ever.
	CooldownSeconds *int64 `json:"cooldown_seconds,omitempty"`

	// Only the first message a person ever sends, for a welcome.
	FirstOnly *bool `json:"first_only,omitempty"`

	// Start this follow-up for the person. Nothing changes for somebody who is in the middle of it.
	FollowUp *string `json:"follow_up,omitempty"`

	// A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
	ForwardTo *string `json:"forward_to,omitempty"`

	// Only messages from these people.
	From []string `json:"from,omitempty"`

	// Try the rules after this one too.
	GoOn *bool `json:"go_on,omitempty"`

	// Opening hours on the clock of a place.
	Hours *BotsTestChangesHours `json:"hours,omitempty"`

	// Only messages of these kinds, such as `voice` or `image`. Every kind when left out.
	Kinds []string `json:"kinds,omitempty"`

	// Put this label on the chat.
	Label *string `json:"label,omitempty"`

	// The message is marked as read.
	MarkRead *bool `json:"mark_read,omitempty"`

	// `contains` one of the words, is `exact` one of them, `starts_with` one, or fits a `pattern`, a regular expression. One of starts_with, contains, exact, pattern.
	Match *string `json:"match,omitempty"`

	// So many automatic answers one chat gets in an hour, and three times as many in a day. After that the rule is quiet there, because another robot is probably answering it. 20 when left out, 0 means no limit.
	MostAnswersPerHour *int64 `json:"most_answers_per_hour,omitempty"`

	// What you call the rule in lists.
	Name *string `json:"name,omitempty"`

	// The rule stays and does nothing.
	Paused *bool `json:"paused,omitempty"`

	// Quote the message in the reply.
	Quote *bool `json:"quote,omitempty"`

	// An emoji the message gets.
	React *string `json:"react,omitempty"`

	// `{{name}}`, `{{phone}}` and `{{text}}` are filled in.
	Reply *FollowUpsUpdateStepsItemContent `json:"reply,omitempty"`

	// Show "typing" for this long before the reply. At most 30.
	TypingSeconds *int64 `json:"typing_seconds,omitempty"`

	// Upper and lower case count as the same. Empty means every message.
	Words []string `json:"words,omitempty"`
}

// SchedulesCancel is what Schedules.Cancel takes.
type SchedulesCancel struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the schedule, from `schedules.list`.
	ID string `json:"id"`
}

// SchedulesCreate is what Schedules.Create takes.
type SchedulesCreate struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// A bot begins a conversation at that time, in place of a message.
	Bot *Begin `json:"bot,omitempty"`

	// What to send. Leave it out when a bot begins instead.
	Content *Content `json:"content,omitempty"`

	// For a monthly repeat, 1 to 31. A shorter month uses its last day.
	DayOfMonth *int64 `json:"day_of_month,omitempty"`

	// No more after this moment, in Unix seconds.
	EndsAt *int64 `json:"ends_at,omitempty"`

	Extras *Extras `json:"extras,omitempty"`

	// The first time, in Unix seconds.
	FirstAt int64 `json:"first_at"`

	// Stop after this many messages.
	Most *int64 `json:"most,omitempty"`

	// Your own name for it.
	Name *string `json:"name,omitempty"`

	// How often it goes out again. Without it, once.
	Repeat *Repeat `json:"repeat,omitempty"`

	// The clock the repeats follow, such as `Europe/London`. Summer time is taken into account. UTC when left out.
	Timezone *string `json:"timezone,omitempty"`

	To Destination `json:"to"`

	// For a weekly repeat: 0 or 7 is Sunday, 6 is Saturday. The day of `first_at` when left out.
	Weekdays []int64 `json:"weekdays,omitempty"`
}

// SchedulesGet is what Schedules.Get takes.
type SchedulesGet struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the schedule, from `schedules.list`.
	ID string `json:"id"`
}

// SchedulesList is what Schedules.List takes.
type SchedulesList struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Only schedules in this state.
	Status *string `json:"status,omitempty"`
}

// SchedulesPause is what Schedules.Pause takes.
type SchedulesPause struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the schedule, from `schedules.list`.
	ID string `json:"id"`
}

// SchedulesResume is what Schedules.Resume takes.
type SchedulesResume struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the schedule, from `schedules.list`.
	ID string `json:"id"`
}

// ServerAudit is what Server.Audit takes.
type ServerAudit struct {
	// Continue from `next_before` of the page you have.
	Before *int64 `json:"before,omitempty"`

	// Only what was done on this device.
	Device *string `json:"device,omitempty"`

	// Only what was refused or failed.
	Failed *bool `json:"failed,omitempty"`

	// The id of an API key, or `owner`.
	Key *string `json:"key,omitempty"`

	// 1 to 1000, 100 when left out.
	Limit *int64 `json:"limit,omitempty"`

	// Such as `messages.send`, or `messages` for all of that area.
	Operation *string `json:"operation,omitempty"`

	// Unix seconds.
	Since *int64 `json:"since,omitempty"`

	// Unix seconds.
	Until *int64 `json:"until,omitempty"`
}

// ServerChangeSettings is what Server.ChangeSettings takes.
type ServerChangeSettings = ChangeSettings

// ServerStats is what Server.Stats takes.
type ServerStats struct {
	// Only this chat. For a group the answer also says who wrote most.
	Chat *string `json:"chat,omitempty"`

	// This many days, today included: 1 to 366, 30 when left out.
	Days *int64 `json:"days,omitempty"`

	// One number per day, or per hour for at most 31 days. One of day, hour.
	Each *string `json:"each,omitempty"`

	// Such as `Europe/London`. Where a day begins depends on it. UTC when left out.
	TimeZone *string `json:"time_zone,omitempty"`
}

// SpeechSay is what Speech.Say takes.
type SpeechSay = Say

// StatusDelete is what Status.Delete takes.
type StatusDelete struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the message, from the answer to sending it or from an event.
	ID string `json:"id"`
}

// StatusList is what Status.List takes.
type StatusList struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Only the updates of this person.
	Contact *string `json:"contact,omitempty"`
}

// StatusPostImage is what Status.PostImage takes.
type StatusPostImage struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Who can see it. Everyone in the address book when left out.
	Audience []Address `json:"audience,omitempty"`

	// The words under the file. The marks for bold and italic work here too.
	Caption *string `json:"caption,omitempty"`

	File Media `json:"file"`

	// Post it in the status of this group. Its members see it, and `audience` stays empty.
	Group *Address `json:"group,omitempty"`

	// Let the people who see it share it further.
	Reshare *bool `json:"reshare,omitempty"`

	// Unix time in seconds to post it at. It is posted at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// StatusPostText is what Status.PostText takes.
type StatusPostText struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Who can see it. Everyone in the address book when left out.
	Audience []Address `json:"audience,omitempty"`

	// The colour behind the text, such as `#1F7A5C`.
	Background *string `json:"background,omitempty"`

	// The colour of the text. White when left out.
	Color *string `json:"color,omitempty"`

	// The letters of the status.
	Font *Font `json:"font,omitempty"`

	// Post it in the status of this group. Its members see it, and `audience` stays empty.
	Group *Address `json:"group,omitempty"`

	// Show the page behind the first link in the text, with its picture.
	LinkPreview *bool `json:"link_preview,omitempty"`

	// Let the people who see it share it further.
	Reshare *bool `json:"reshare,omitempty"`

	// Unix time in seconds to post it at. It is posted at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// The words of the status.
	Text string `json:"text"`

	// Wait up to this many seconds for WhatsApp's answer.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// StatusPostVideo is what Status.PostVideo takes.
type StatusPostVideo struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Who can see it. Everyone in the address book when left out.
	Audience []Address `json:"audience,omitempty"`

	// The words under the file. The marks for bold and italic work here too.
	Caption *string `json:"caption,omitempty"`

	File Media `json:"file"`

	// Post it in the status of this group. Its members see it, and `audience` stays empty.
	Group *Address `json:"group,omitempty"`

	// Let the people who see it share it further.
	Reshare *bool `json:"reshare,omitempty"`

	// Unix time in seconds to post it at. It is posted at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// StatusPostVoice is what Status.PostVoice takes.
type StatusPostVoice struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// Who can hear it. Everyone in the address book when left out.
	Audience []Address `json:"audience,omitempty"`

	File Media `json:"file"`

	// Post it in the status of this group. Its members see it, and `audience` stays empty.
	Group *Address `json:"group,omitempty"`

	// Let the people who see it share it further.
	Reshare *bool `json:"reshare,omitempty"`

	// Unix time in seconds to post it at. It is posted at once when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// Wait up to this many seconds for WhatsApp's answer.
	WaitSeconds *int64 `json:"wait_seconds,omitempty"`
}

// StatusSendMore is what Status.SendMore takes.
type StatusSendMore struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the message, from the answer to sending it or from an event.
	ID string `json:"id"`

	// The people who should see the status too, by phone number.
	Audience []string `json:"audience"`
}

// TemplatesDelete is what Templates.Delete takes.
type TemplatesDelete struct {
	// The id of the template. You choose it when you save one.
	ID string `json:"id"`
}

// TemplatesGet is what Templates.Get takes.
type TemplatesGet struct {
	// The id of the template. You choose it when you save one.
	ID string `json:"id"`
}

// TemplatesSave is what Templates.Save takes.
type TemplatesSave struct {
	// Your own name for it, such as `welcome`.
	ID string `json:"id"`

	// Any kind of message. Its texts may hold places such as `{{name}}`.
	Content FollowUpsUpdateStepsItemContent `json:"content"`
}

// TemplatesSend is what Templates.Send takes.
type TemplatesSend struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The id of the template.
	Template string `json:"template"`

	// Your own data about the message.
	Metadata any `json:"metadata,omitempty"`

	// Unix time in seconds. Sent now when left out.
	SendAt *int64 `json:"send_at,omitempty"`

	// Who gets a message: a phone number with country code, a username such as `@demo`, or the address of a group or channel.
	To string `json:"to"`

	// What stands in its open places, each by its name.
	Variables map[string]string `json:"variables,omitempty"`
}

// WebhooksCreate is what Webhooks.Create takes.
type WebhooksCreate struct {
	// Accept a certificate that cannot be verified. Only for a receiver on your own network.
	AcceptInvalidCertificate *bool `json:"accept_invalid_certificate,omitempty"`

	// Only events of these chats. Empty means every chat.
	Chats []Address `json:"chats,omitempty"`

	// Wait this many seconds after a message for more of the same chat, and give them in one event. Its `payload` is the first message, and `payload.messages` holds all of them. After a minute the event goes out in any case.
	CollectSeconds *int64 `json:"collect_seconds,omitempty"`

	// The device to listen to. Every device when left out.
	Device *string `json:"device,omitempty"`

	// Put the file of a message into its event as base64 when it is at most this many megabytes. Zero puts in none.
	EmbedFilesMb *int64 `json:"embed_files_mb,omitempty"`

	// Put the message as WhatsApp sent it into its event as `payload.raw`, in the same JSON that `messages.raw` gives, where bytes are base64. Missing when `messages.raw` has nothing for it either.
	EmbedRaw *bool `json:"embed_raw,omitempty"`

	// Put the name of the event behind the address, such as `/messages-upsert`. Only with the form of Evolution API.
	EventInAddress *bool `json:"event_in_address,omitempty"`

	// Event names, or `message.*` for a group of them. Empty means every event but `message.sent`, so that a bot that answers everything never answers itself.
	Events []string `json:"events,omitempty"`

	// Whose form the events have. With `evolution_api` a receiver that was written for Evolution API goes on without a change, and `events` takes its names, such as `MESSAGES_UPSERT`. With `waha` the same goes for WAHA and names such as `message.any`, with `openwa` for OpenWA and names such as `message.received`, and with `wuzapi` or `wuzapi_json` for WuzAPI and names such as `ReadReceipt`. With `google_sheets` every message that came or went is a row in your Google Sheet: `url` is the address of the script in it and `secret` the key in that script.
	Form *Form `json:"form,omitempty"`

	// Extra headers for the receiver, such as an authorization.
	Headers map[string]string `json:"headers,omitempty"`

	// Only messages of these kinds, such as `text` or `image`. Empty means every kind. Other events are not affected.
	Kinds []string `json:"kinds,omitempty"`

	// Take one event and no more, for a program that asks something and waits for the answer. The webhook is gone when that event was delivered or given up.
	Once *bool `json:"once,omitempty"`

	// Pause this webhook by itself when this many events in a row could not be delivered. Zero never does. What comes meanwhile waits for up to a week, and one event is tried again at least every five minutes. When it is taken, all go on in their order. Saving the webhook, for example with `paused: false`, lets them go on at once.
	PauseAfterFailures *int64 `json:"pause_after_failures,omitempty"`

	// The webhook stays and gets nothing.
	Paused *bool `json:"paused,omitempty"`

	// How many times an event is sent again when the receiver does not take it. Zero means one try and no more. Left out, it is ten times within about a day.
	Retries *int64 `json:"retries,omitempty"`

	// Wait equally long before every new try: `retry_wait_seconds`, or five seconds without it.
	RetrySameWait *bool `json:"retry_same_wait,omitempty"`

	// Seconds before the second try. Each later wait is twice as long as the one before, up to eight hours. Left out, the waits go from five seconds to eight hours.
	RetryWaitSeconds *int64 `json:"retry_wait_seconds,omitempty"`

	// Signs every request. The server's own secret is used when you leave it out.
	Secret *string `json:"secret,omitempty"`

	// Nothing from channels.
	SkipChannels *bool `json:"skip_channels,omitempty"`

	// Leave out chats with one person.
	SkipDirect *bool `json:"skip_direct,omitempty"`

	// Nothing from groups.
	SkipGroups *bool `json:"skip_groups,omitempty"`

	// Leave out what this number sent itself.
	SkipOwn *bool `json:"skip_own,omitempty"`

	// No statuses of contacts.
	SkipStatuses *bool `json:"skip_statuses,omitempty"`

	// Gone after this moment, in Unix seconds.
	Until *int64 `json:"until,omitempty"`

	// Where to send the events. Several addresses are separated by commas. A queue server can stand here too: `amqp://user:password@host/vhost?queue=name` for RabbitMQ, `nats://host/subject`, `kafka://host/topic`, `sqs://key:secret@sqs.region.amazonaws.com/account/queue` or `pusher://key:secret@host/app`. Its password is shown as `***`, and stays as it is when you save it that way.
	URL *string `json:"url,omitempty"`
}

// WebhooksDelete is what Webhooks.Delete takes.
type WebhooksDelete struct {
	// The id of the webhook, from `webhooks.list`.
	ID string `json:"id"`
}

// WebhooksDeliveries is what Webhooks.Deliveries takes.
type WebhooksDeliveries struct {
	// The id of the webhook, from `webhooks.list`.
	ID string `json:"id"`

	// Continue before the `id` of the last one you have.
	Before *int64 `json:"before,omitempty"`

	// Only the delivery with this `id`, and with it its tries.
	Delivery *int64 `json:"delivery,omitempty"`

	// 1 to 200, 50 when left out.
	Limit *int64 `json:"limit,omitempty"`

	// `delivered`, `waiting` or `failed`.
	State *string `json:"state,omitempty"`
}

// WebhooksGet is what Webhooks.Get takes.
type WebhooksGet struct {
	// The id of the webhook, from `webhooks.list`.
	ID string `json:"id"`
}

// WebhooksList is what Webhooks.List takes.
type WebhooksList struct {
	// Only the webhooks of this device.
	Device *string `json:"device,omitempty"`
}

// WebhooksResend is what Webhooks.Resend takes.
type WebhooksResend struct {
	// The id of the webhook that should get the events again.
	ID int64 `json:"id"`
}

// WebhooksResendFailed is what Webhooks.ResendFailed takes.
type WebhooksResendFailed struct {
	// The id of the webhook, from `webhooks.list`.
	ID string `json:"id"`

	// Only these events, such as `message`.
	Events []string `json:"events,omitempty"`

	// Unix seconds. Everything since then goes out once more, also what was accepted. Without it, only what failed.
	Since *int64 `json:"since,omitempty"`

	// Unix seconds. Now, when it is left out.
	Until *int64 `json:"until,omitempty"`
}

// WebhooksTest is what Webhooks.Test takes.
type WebhooksTest struct {
	// The id of the webhook, from `webhooks.list`.
	ID string `json:"id"`
}

// WebhooksUpdate is what Webhooks.Update takes.
type WebhooksUpdate struct {
	ID string `json:"id"`

	// Accept a certificate that cannot be verified. Only for a receiver on your own network.
	AcceptInvalidCertificate *bool `json:"accept_invalid_certificate,omitempty"`

	// Only events of these chats. Empty means every chat.
	Chats []string `json:"chats,omitempty"`

	// Wait this many seconds after a message for more of the same chat, and give them in one event. Its `payload` is the first message, and `payload.messages` holds all of them. After a minute the event goes out in any case.
	CollectSeconds *int64 `json:"collect_seconds,omitempty"`

	// Put the file of a message into its event as base64 when it is at most this many megabytes. Zero puts in none.
	EmbedFilesMb *int64 `json:"embed_files_mb,omitempty"`

	// Put the message as WhatsApp sent it into its event as `payload.raw`, in the same JSON that `messages.raw` gives, where bytes are base64. Missing when `messages.raw` has nothing for it either.
	EmbedRaw *bool `json:"embed_raw,omitempty"`

	// Put the name of the event behind the address, such as `/messages-upsert`. Only with the form of Evolution API.
	EventInAddress *bool `json:"event_in_address,omitempty"`

	// Event names, or `message.*` for a group of them. Empty means every event but `message.sent`, so that a bot that answers everything never answers itself.
	Events []string `json:"events,omitempty"`

	// Whose form the events have. With `evolution_api` a receiver that was written for Evolution API goes on without a change, and `events` takes its names, such as `MESSAGES_UPSERT`. With `waha` the same goes for WAHA and names such as `message.any`, with `openwa` for OpenWA and names such as `message.received`, and with `wuzapi` or `wuzapi_json` for WuzAPI and names such as `ReadReceipt`. With `google_sheets` every message that came or went is a row in your Google Sheet: `url` is the address of the script in it and `secret` the key in that script. One of wavepost, evolution_api, waha, openwa, wuzapi, wuzapi_json, google_sheets.
	Form *string `json:"form,omitempty"`

	// Extra headers for the receiver, such as an authorization.
	Headers map[string]string `json:"headers,omitempty"`

	// Only messages of these kinds, such as `text` or `image`. Empty means every kind. Other events are not affected.
	Kinds []string `json:"kinds,omitempty"`

	// Take one event and no more, for a program that asks something and waits for the answer. The webhook is gone when that event was delivered or given up.
	Once *bool `json:"once,omitempty"`

	// Pause this webhook by itself when this many events in a row could not be delivered. Zero never does. What comes meanwhile waits for up to a week, and one event is tried again at least every five minutes. When it is taken, all go on in their order. Saving the webhook, for example with `paused: false`, lets them go on at once.
	PauseAfterFailures *int64 `json:"pause_after_failures,omitempty"`

	// The webhook stays and gets nothing.
	Paused *bool `json:"paused,omitempty"`

	// How many times an event is sent again when the receiver does not take it. Zero means one try and no more. Left out, it is ten times within about a day.
	Retries *int64 `json:"retries,omitempty"`

	// Wait equally long before every new try: `retry_wait_seconds`, or five seconds without it.
	RetrySameWait *bool `json:"retry_same_wait,omitempty"`

	// Seconds before the second try. Each later wait is twice as long as the one before, up to eight hours. Left out, the waits go from five seconds to eight hours.
	RetryWaitSeconds *int64 `json:"retry_wait_seconds,omitempty"`

	// Signs every request. The server's own secret is used when you leave it out.
	Secret *string `json:"secret,omitempty"`

	// Nothing from channels.
	SkipChannels *bool `json:"skip_channels,omitempty"`

	// Leave out chats with one person.
	SkipDirect *bool `json:"skip_direct,omitempty"`

	// Nothing from groups.
	SkipGroups *bool `json:"skip_groups,omitempty"`

	// Leave out what this number sent itself.
	SkipOwn *bool `json:"skip_own,omitempty"`

	// No statuses of contacts.
	SkipStatuses *bool `json:"skip_statuses,omitempty"`

	// Gone after this moment, in Unix seconds.
	Until *int64 `json:"until,omitempty"`

	// Where to send the events. Several addresses are separated by commas. A queue server can stand here too: `amqp://user:password@host/vhost?queue=name` for RabbitMQ, `nats://host/subject`, `kafka://host/topic`, `sqs://key:secret@sqs.region.amazonaws.com/account/queue` or `pusher://key:secret@host/app`. Its password is shown as `***`, and stays as it is when you save it that way.
	URL *string `json:"url,omitempty"`
}

// WhatsappBots is what Whatsapp.Bots takes.
type WhatsappBots struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`
}

// WhatsappNode is what Whatsapp.Node takes.
type WhatsappNode struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	Node Node `json:"node"`
}

// WhatsappQuery is what Whatsapp.Query takes.
type WhatsappQuery struct {
	// The id of a device, or `default` for the only one there is.
	Device string `json:"device"`

	// The number of the document, such as `9926858900719341`.
	Document string `json:"document"`

	// What the document is called.
	Name *string `json:"name,omitempty"`

	// What the document asks for, as JSON.
	Variables any `json:"variables,omitempty"`
}

var payloads = map[string]func() any{
	// BlastCompletedPayload
	"blast.completed": func() any { return new(BlastCompletedPayload) },

	// BlastPausedPayload
	"blast.paused": func() any { return new(BlastPausedPayload) },

	// BotEndedPayload
	"bot.ended": func() any { return new(BotEndedPayload) },

	// BotFailedPayload
	"bot.failed": func() any { return new(BotFailedPayload) },

	// BotPausedPayload
	"bot.paused": func() any { return new(BotPausedPayload) },

	// BotResumedPayload
	"bot.resumed": func() any { return new(BotResumedPayload) },

	// BotStartedPayload
	"bot.started": func() any { return new(BotStartedPayload) },

	// CallAcceptPayload
	"call.accept": func() any { return new(CallAcceptPayload) },

	// CallConnectedPayload
	"call.connected": func() any { return new(CallConnectedPayload) },

	// CallEndedPayload
	"call.ended": func() any { return new(CallEndedPayload) },

	// CallLoggedPayload
	"call.logged": func() any { return new(CallLoggedPayload) },

	// CallOfferPayload
	"call.offer": func() any { return new(CallOfferPayload) },

	// CallRecordingPayload
	"call.recording": func() any { return new(CallRecordingPayload) },

	// CallRejectPayload
	"call.reject": func() any { return new(CallRejectPayload) },

	// CallTerminatePayload
	"call.terminate": func() any { return new(CallTerminatePayload) },

	// ChatChangedPayload
	"chat.changed": func() any { return new(ChatChangedPayload) },

	// ChatPresencePayload
	"chat_presence": func() any { return new(ChatPresencePayload) },

	// CloudNewsPayload
	"cloud.news": func() any { return new(CloudNewsPayload) },

	// CommunityGroupsPayload
	"community.groups": func() any { return new(CommunityGroupsPayload) },

	// ContactAboutPayload
	"contact.about": func() any { return new(ContactAboutPayload) },

	// ContactBlockedPayload
	"contact.blocked": func() any { return new(ContactBlockedPayload) },

	// ContactFavoritesPayload
	"contact.favorites": func() any { return new(ContactFavoritesPayload) },

	// ContactNumberChangedPayload
	"contact.number_changed": func() any { return new(ContactNumberChangedPayload) },

	// ContactOptedInPayload
	"contact.opted_in": func() any { return new(ContactOptedInPayload) },

	// ContactOptedOutPayload
	"contact.opted_out": func() any { return new(ContactOptedOutPayload) },

	// ContactPhoneNotePayload
	"contact.phone_note": func() any { return new(ContactPhoneNotePayload) },

	// ContactPicturePayload
	"contact.picture": func() any { return new(ContactPicturePayload) },

	// ContactUnblockedPayload
	"contact.unblocked": func() any { return new(ContactUnblockedPayload) },

	// DeviceConnectedPayload
	"device.connected": func() any { return new(DeviceConnectedPayload) },

	// DeviceCreatedPayload
	"device.created": func() any { return new(DeviceCreatedPayload) },

	// DeviceDisconnectedPayload
	"device.disconnected": func() any { return new(DeviceDisconnectedPayload) },

	// DeviceLinkFailedPayload
	"device.link_failed": func() any { return new(DeviceLinkFailedPayload) },

	// DeviceLoggedOutPayload
	"device.logged_out": func() any { return new(DeviceLoggedOutPayload) },

	// DeviceOutdatedPayload
	"device.outdated": func() any { return new(DeviceOutdatedPayload) },

	// DevicePasskeyPayload
	"device.passkey": func() any { return new(DevicePasskeyPayload) },

	// DeviceQRPayload
	"device.qr": func() any { return new(DeviceQRPayload) },

	// DeviceQRExpiredPayload
	"device.qr_expired": func() any { return new(DeviceQRExpiredPayload) },

	// DeviceReachoutTimelockPayload
	"device.reachout_timelock": func() any { return new(DeviceReachoutTimelockPayload) },

	// DeviceRemovedPayload
	"device.removed": func() any { return new(DeviceRemovedPayload) },

	// DeviceSelfTestPayload
	"device.self_test": func() any { return new(DeviceSelfTestPayload) },

	// DeviceTemporaryBanPayload
	"device.temporary_ban": func() any { return new(DeviceTemporaryBanPayload) },

	// FollowUpAnsweredPayload
	"follow_up.answered": func() any { return new(FollowUpAnsweredPayload) },

	// FollowUpEndedPayload
	"follow_up.ended": func() any { return new(FollowUpEndedPayload) },

	// GroupInfoPayload
	"group.info": func() any { return new(GroupInfoPayload) },

	// GroupJoinedPayload
	"group.joined": func() any { return new(GroupJoinedPayload) },

	// GroupParticipantsPayload
	"group.participants": func() any { return new(GroupParticipantsPayload) },

	// HistoryFailedPayload
	"history.failed": func() any { return new(HistoryFailedPayload) },

	// HistoryReceivedPayload
	"history.received": func() any { return new(HistoryReceivedPayload) },

	// LabelAssociationPayload
	"label.association": func() any { return new(LabelAssociationPayload) },

	// LabelEditPayload
	"label.edit": func() any { return new(LabelEditPayload) },

	// MessagePayload
	"message": func() any { return new(MessagePayload) },

	// MessageAckPayload
	"message.ack": func() any { return new(MessageAckPayload) },

	// MessageDeletedPayload
	"message.deleted": func() any { return new(MessageDeletedPayload) },

	// MessageEditedPayload
	"message.edited": func() any { return new(MessageEditedPayload) },

	// MessageEventAnswerPayload
	"message.event_answer": func() any { return new(MessageEventAnswerPayload) },

	// MessageFailedPayload
	"message.failed": func() any { return new(MessageFailedPayload) },

	// MessageNeedsApprovalPayload
	"message.needs_approval": func() any { return new(MessageNeedsApprovalPayload) },

	// MessagePinnedPayload
	"message.pinned": func() any { return new(MessagePinnedPayload) },

	// MessagePollVotePayload
	"message.poll_vote": func() any { return new(MessagePollVotePayload) },

	// MessageReactionPayload
	"message.reaction": func() any { return new(MessageReactionPayload) },

	// MessageRefusedPayload
	"message.refused": func() any { return new(MessageRefusedPayload) },

	// MessageRevokedPayload
	"message.revoked": func() any { return new(MessageRevokedPayload) },

	// MessageSentPayload
	"message.sent": func() any { return new(MessageSentPayload) },

	// MessageStarredPayload
	"message.starred": func() any { return new(MessageStarredPayload) },

	// MessageUnreadablePayload
	"message.unreadable": func() any { return new(MessageUnreadablePayload) },

	// NewsletterMessagePayload
	"newsletter.message": func() any { return new(NewsletterMessagePayload) },

	// PresencePayload
	"presence": func() any { return new(PresencePayload) },
}
