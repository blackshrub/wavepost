// Made by clients/make.mjs from /v1/openapi.json. Do not change it by hand.

package wavepost

import (
	"context"
	"net/http"
)

// API has every operation of the gateway, in groups.
type API struct {
	Blasts BlastsAPI

	Bots BotsAPI

	Business BusinessAPI

	Calls CallsAPI

	Channels ChannelsAPI

	Chats ChatsAPI

	Chatwoot ChatwootAPI

	Cloud CloudAPI

	Codes CodesAPI

	Communities CommunitiesAPI

	Contacts ContactsAPI

	Devices DevicesAPI

	Events EventsAPI

	FollowUps FollowUpsAPI

	Groups GroupsAPI

	Incoming IncomingAPI

	Keys KeysAPI

	Labels LabelsAPI

	Media MediaAPI

	Messages MessagesAPI

	OptOuts OptOutsAPI

	Plugins PluginsAPI

	Privacy PrivacyAPI

	Profile ProfileAPI

	Proxies ProxiesAPI

	QuickReplies QuickRepliesAPI

	Relay RelayAPI

	Rules RulesAPI

	Schedules SchedulesAPI

	Server ServerAPI

	Speech SpeechAPI

	Status StatusAPI

	Templates TemplatesAPI

	Webhooks WebhooksAPI

	Whatsapp WhatsappAPI
}

func newAPI(c *Client) API {
	return API{
		BlastsAPI{c},
		BotsAPI{c},
		BusinessAPI{c},
		CallsAPI{c},
		ChannelsAPI{c},
		ChatsAPI{c},
		ChatwootAPI{c},
		CloudAPI{c},
		CodesAPI{c},
		CommunitiesAPI{c},
		ContactsAPI{c},
		DevicesAPI{c},
		EventsAPI{c},
		FollowUpsAPI{c},
		GroupsAPI{c},
		IncomingAPI{c},
		KeysAPI{c},
		LabelsAPI{c},
		MediaAPI{c},
		MessagesAPI{c},
		OptOutsAPI{c},
		PluginsAPI{c},
		PrivacyAPI{c},
		ProfileAPI{c},
		ProxiesAPI{c},
		QuickRepliesAPI{c},
		RelayAPI{c},
		RulesAPI{c},
		SchedulesAPI{c},
		ServerAPI{c},
		SpeechAPI{c},
		StatusAPI{c},
		TemplatesAPI{c},
		WebhooksAPI{c},
		WhatsappAPI{c},
	}
}

// BlastsAPI has the operations of the group blasts.
type BlastsAPI struct{ c *Client }

// End a blast. Nobody else gets it.
func (g BlastsAPI) Cancel(ctx context.Context, in BlastsCancel, options ...Option) (Blast, error) {
	return call[Blast](ctx, g.c, "POST", "/v1/devices/{device}/blasts/{id}/cancel", in, options)
}

// Send one message to many people with a pause between them. Only write to people who agreed to it.
func (g BlastsAPI) Create(ctx context.Context, in BlastsCreate, options ...Option) (Blast, error) {
	return call[Blast](ctx, g.c, "POST", "/v1/devices/{device}/blasts", in, options)
}

// Read how far a blast got.
func (g BlastsAPI) Get(ctx context.Context, in BlastsGet, options ...Option) (Blast, error) {
	return call[Blast](ctx, g.c, "GET", "/v1/devices/{device}/blasts/{id}", in, options)
}

// List the blasts with how far they got, newest first.
func (g BlastsAPI) List(ctx context.Context, in BlastsList, options ...Option) ([]Blast, error) {
	return call[[]Blast](ctx, g.c, "GET", "/v1/devices/{device}/blasts", in, options)
}

// Pause a blast.
func (g BlastsAPI) Pause(ctx context.Context, in BlastsPause, options ...Option) (Blast, error) {
	return call[Blast](ctx, g.c, "POST", "/v1/devices/{device}/blasts/{id}/pause", in, options)
}

// Check a list of people and see the first messages, without sending anything.
func (g BlastsAPI) Preview(ctx context.Context, in BlastsPreview, options ...Option) (Preview, error) {
	return call[Preview](ctx, g.c, "POST", "/v1/devices/{device}/blasts/preview", in, options)
}

// List the people of a blast and what happened to each message.
func (g BlastsAPI) Recipients(ctx context.Context, in BlastsRecipients, options ...Option) ([]Recipient, error) {
	return call[[]Recipient](ctx, g.c, "GET", "/v1/devices/{device}/blasts/{id}/recipients", in, options)
}

// Continue a paused blast.
func (g BlastsAPI) Resume(ctx context.Context, in BlastsResume, options ...Option) (Blast, error) {
	return call[Blast](ctx, g.c, "POST", "/v1/devices/{device}/blasts/{id}/resume", in, options)
}

// Send a blast once more to everyone it failed for. Nobody who got it gets it twice.
func (g BlastsAPI) Retry(ctx context.Context, in BlastsRetry, options ...Option) (Blast, error) {
	return call[Blast](ctx, g.c, "POST", "/v1/devices/{device}/blasts/{id}/retry", in, options)
}

// BotsAPI has the operations of the group bots.
type BotsAPI struct{ c *Client }

// Read where a bot and one chat stand.
func (g BotsAPI) Conversation(ctx context.Context, in BotsConversation, options ...Option) (Talk, error) {
	return call[Talk](ctx, g.c, "GET", "/v1/devices/{device}/bot-conversations/{chat}", in, options)
}

// List the chats that a bot talks in, or is paused in.
func (g BotsAPI) Conversations(ctx context.Context, in BotsConversations, options ...Option) ([]Talk, error) {
	return call[[]Talk](ctx, g.c, "GET", "/v1/devices/{device}/bot-conversations", in, options)
}

// Let a program answer the people who write: your own, n8n, Typebot, Dify, Flowise, OpenAI, Langflow, Dialogflow and more.
func (g BotsAPI) Create(ctx context.Context, in BotsCreate, options ...Option) (Bot, error) {
	return call[Bot](ctx, g.c, "POST", "/v1/devices/{device}/bots", in, options)
}

// Remove a bot and its conversations. The messages stay.
func (g BotsAPI) Delete(ctx context.Context, in BotsDelete, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "DELETE", "/v1/devices/{device}/bots/{id}", in, options)
}

// End a conversation, and a pause with it. The next message starts a new one.
func (g BotsAPI) End(ctx context.Context, in BotsEnd, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "DELETE", "/v1/devices/{device}/bot-conversations/{chat}", in, options)
}

// Read one bot.
func (g BotsAPI) Get(ctx context.Context, in BotsGet, options ...Option) (Bot, error) {
	return call[Bot](ctx, g.c, "GET", "/v1/devices/{device}/bots/{id}", in, options)
}

// List the bots of a device.
func (g BotsAPI) List(ctx context.Context, in BotsList, options ...Option) ([]Bot, error) {
	return call[[]Bot](ctx, g.c, "GET", "/v1/devices/{device}/bots", in, options)
}

// List the models of OpenAI or a service that speaks like it, to choose one for a bot.
func (g BotsAPI) Models(ctx context.Context, in BotsModels, options ...Option) ([]string, error) {
	return call[[]string](ctx, g.c, "POST", "/v1/devices/{device}/bots/models", in, options)
}

// Make the bots of a device quiet in one chat, also in one where no bot talked yet.
func (g BotsAPI) Pause(ctx context.Context, in BotsPause, options ...Option) (Talk, error) {
	return call[Talk](ctx, g.c, "POST", "/v1/devices/{device}/bot-conversations/{chat}/pause", in, options)
}

// Let the bot answer in a chat again, from where it was.
func (g BotsAPI) Resume(ctx context.Context, in BotsResume, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "POST", "/v1/devices/{device}/bot-conversations/{chat}/resume", in, options)
}

// Start a bot in a chat without waiting for a message there. It ends a pause and the conversation before.
func (g BotsAPI) Start(ctx context.Context, in BotsStart, options ...Option) (Talk, error) {
	return call[Talk](ctx, g.c, "POST", "/v1/devices/{device}/bots/{id}/start", in, options)
}

// Ask a bot something and read its answer here. Nothing goes to WhatsApp.
func (g BotsAPI) Test(ctx context.Context, in BotsTest, options ...Option) (Tried2, error) {
	return call[Tried2](ctx, g.c, "POST", "/v1/devices/{device}/bots/{id}/test", in, options)
}

// Change a bot. Only the fields you send change, and a key you leave out stays.
func (g BotsAPI) Update(ctx context.Context, in BotsUpdate, options ...Option) (Bot, error) {
	return call[Bot](ctx, g.c, "PATCH", "/v1/devices/{device}/bots/{id}", in, options)
}

// BusinessAPI has the operations of the group business.
type BusinessAPI struct{ c *Client }

// Put products of this number together under one name.
func (g BusinessAPI) AddCollection(ctx context.Context, in BusinessAddCollection2, options ...Option) (CollectionState, error) {
	return call[CollectionState](ctx, g.c, "POST", "/v1/devices/{device}/business/collections", in, options)
}

// Add a product to the catalog of this number. The first one makes the catalog too.
func (g BusinessAPI) AddProduct(ctx context.Context, in BusinessAddProduct2, options ...Option) (Product, error) {
	return call[Product](ctx, g.c, "POST", "/v1/devices/{device}/business/products", in, options)
}

// Change the business profile of this number. Only the fields you send change.
func (g BusinessAPI) Change(ctx context.Context, in BusinessChange2, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "PATCH", "/v1/devices/{device}/business", in, options)
}

// Rename a collection of this number, or put products in and take them out.
func (g BusinessAPI) ChangeCollection(ctx context.Context, in BusinessChangeCollection, options ...Option) (CollectionState, error) {
	return call[CollectionState](ctx, g.c, "PATCH", "/v1/devices/{device}/business/collections/{collection}", in, options)
}

// Change, hide or show a product of this number. Only the fields you send change.
func (g BusinessAPI) ChangeProduct(ctx context.Context, in BusinessChangeProduct, options ...Option) (Product, error) {
	return call[Product](ctx, g.c, "PATCH", "/v1/devices/{device}/business/products/{product}", in, options)
}

// List the collections of a business with their products.
func (g BusinessAPI) Collections(ctx context.Context, in BusinessCollections, options ...Option) (Collections, error) {
	return call[Collections](ctx, g.c, "GET", "/v1/devices/{device}/business/{business}/collections", in, options)
}

// Delete a collection of this number. Its products stay in the catalog.
func (g BusinessAPI) DeleteCollection(ctx context.Context, in BusinessDeleteCollection, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "DELETE", "/v1/devices/{device}/business/collections/{collection}", in, options)
}

// Delete a product from the catalog of this number.
func (g BusinessAPI) DeleteProduct(ctx context.Context, in BusinessDeleteProduct, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "DELETE", "/v1/devices/{device}/business/products/{product}", in, options)
}

// Read the business profile of a contact or of this number.
func (g BusinessAPI) Get(ctx context.Context, in BusinessGet, options ...Option) (Business, error) {
	return call[Business](ctx, g.c, "GET", "/v1/devices/{device}/business/{business}", in, options)
}

// Read what someone ordered. The order message holds the `order` id and the `token`.
func (g BusinessAPI) Order(ctx context.Context, in BusinessOrder, options ...Option) (Order, error) {
	return call[Order](ctx, g.c, "GET", "/v1/devices/{device}/business/{business}/orders/{order}", in, options)
}

// List the products a business sells on WhatsApp.
func (g BusinessAPI) Products(ctx context.Context, in BusinessProducts, options ...Option) (Products, error) {
	return call[Products](ctx, g.c, "GET", "/v1/devices/{device}/business/{business}/products", in, options)
}

// Remove the cover photo of the business profile, named by the id that WhatsApp gave it.
func (g BusinessAPI) RemoveCover(ctx context.Context, in BusinessRemoveCover, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "DELETE", "/v1/devices/{device}/business/cover/{photo}", in, options)
}

// CallsAPI has the operations of the group calls.
type CallsAPI struct{ c *Client }

// Answer a call that is ringing.
func (g CallsAPI) Answer(ctx context.Context, in CallsAnswer, options ...Option) (LiveCall, error) {
	return call[LiveCall](ctx, g.c, "POST", "/v1/devices/{device}/calls/{call}/answer", in, options)
}

// Read the call this device is in, or was in last.
func (g CallsAPI) Current(ctx context.Context, in CallsCurrent, options ...Option) (Current, error) {
	return call[Current](ctx, g.c, "GET", "/v1/devices/{device}/calls/current", in, options)
}

// Delete the recording of a call.
func (g CallsAPI) DeleteRecording(ctx context.Context, in CallsDeleteRecording, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "DELETE", "/v1/devices/{device}/calls/{call}/recording", in, options)
}

// Read one call and how it ended.
func (g CallsAPI) Get(ctx context.Context, in CallsGet, options ...Option) (Call, error) {
	return call[Call](ctx, g.c, "GET", "/v1/devices/{device}/calls/{call}", in, options)
}

// End a call, or stop calling before it is answered.
func (g CallsAPI) HangUp(ctx context.Context, in CallsHangUp, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "POST", "/v1/devices/{device}/calls/{call}/hangup", in, options)
}

// Make a link that starts a call for whoever opens it.
func (g CallsAPI) Link(ctx context.Context, in CallsLink, options ...Option) (Link, error) {
	return call[Link](ctx, g.c, "POST", "/v1/devices/{device}/calls/link", in, options)
}

// List the calls this number got and made, newest first.
func (g CallsAPI) List(ctx context.Context, in CallsList, options ...Option) (Calls, error) {
	return call[Calls](ctx, g.c, "GET", "/v1/devices/{device}/calls", in, options)
}

// Mute or unmute your side of a call.
func (g CallsAPI) Mute(ctx context.Context, in CallsMute, options ...Option) (LiveCall, error) {
	return call[LiveCall](ctx, g.c, "PUT", "/v1/devices/{device}/calls/{call}/mute", in, options)
}

// Play a sound file into a call, or speak words into it.
func (g CallsAPI) Play(ctx context.Context, in CallsPlay, options ...Option) (LiveCall, error) {
	return call[LiveCall](ctx, g.c, "POST", "/v1/devices/{device}/calls/{call}/play", in, options)
}

// Record both sides of a call as a stereo WAV file, your side left.
func (g CallsAPI) Record(ctx context.Context, in CallsRecord, options ...Option) (LiveCall, error) {
	return call[LiveCall](ctx, g.c, "POST", "/v1/devices/{device}/calls/{call}/record", in, options)
}

// Download the recording of a call.
func (g CallsAPI) Recording(ctx context.Context, in CallsRecording, options ...Option) (*http.Response, error) {
	return open(ctx, g.c, "GET", "/v1/devices/{device}/calls/{call}/recording", in, options)
}

// Decline a call that is ringing.
func (g CallsAPI) Reject(ctx context.Context, in CallsReject, options ...Option) (Call, error) {
	return call[Call](ctx, g.c, "POST", "/v1/devices/{device}/calls/{call}/reject", in, options)
}

// Call someone. It can play a file or speak words and hang up, or carry the voice of a connected client.
func (g CallsAPI) Start(ctx context.Context, in CallsStart, options ...Option) (LiveCall, error) {
	return call[LiveCall](ctx, g.c, "POST", "/v1/devices/{device}/calls", in, options)
}

// Stop the file that plays in a call.
func (g CallsAPI) StopPlaying(ctx context.Context, in CallsStopPlaying, options ...Option) (LiveCall, error) {
	return call[LiveCall](ctx, g.c, "DELETE", "/v1/devices/{device}/calls/{call}/play", in, options)
}

// Finish a recording and go on with the call.
func (g CallsAPI) StopRecording(ctx context.Context, in CallsStopRecording, options ...Option) (LiveCall, error) {
	return call[LiveCall](ctx, g.c, "POST", "/v1/devices/{device}/calls/{call}/record/stop", in, options)
}

// Write down what was said in a recorded call, each side for itself.
func (g CallsAPI) Words(ctx context.Context, in CallsWords, options ...Option) (CallWords, error) {
	return call[CallWords](ctx, g.c, "POST", "/v1/devices/{device}/calls/{call}/words", in, options)
}

// ChannelsAPI has the operations of the group channels.
type ChannelsAPI struct{ c *Client }

// Read how many admins a channel has, and how this number shows itself as one of them.
func (g ChannelsAPI) Admins(ctx context.Context, in ChannelsAdmins, options ...Option) (ChannelTeam, error) {
	return call[ChannelTeam](ctx, g.c, "GET", "/v1/devices/{device}/channels/{channel}/admins", in, options)
}

// Accept an invitation to become an admin of a channel.
func (g ChannelsAPI) BecomeAdmin(ctx context.Context, in ChannelsBecomeAdmin, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "POST", "/v1/devices/{device}/channels/{channel}/admins/accept", in, options)
}

// List the countries that channels can be searched in.
func (g ChannelsAPI) Countries(ctx context.Context, options ...Option) ([]Country, error) {
	return call[[]Country](ctx, g.c, "GET", "/v1/channels/countries", nil, options)
}

// Read how the views and reactions of a channel's messages changed.
func (g ChannelsAPI) Counts(ctx context.Context, in ChannelsCounts, options ...Option) ([]ChannelMessage, error) {
	return call[[]ChannelMessage](ctx, g.c, "GET", "/v1/devices/{device}/channels/{channel}/counts", in, options)
}

// Create a channel.
func (g ChannelsAPI) Create(ctx context.Context, in ChannelsCreate, options ...Option) (Channel, error) {
	return call[Channel](ctx, g.c, "POST", "/v1/devices/{device}/channels", in, options)
}

// Delete a channel for everyone.
func (g ChannelsAPI) Delete(ctx context.Context, in ChannelsDelete, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "DELETE", "/v1/devices/{device}/channels/{channel}", in, options)
}

// Take the admin role from a person in a channel.
func (g ChannelsAPI) Demote(ctx context.Context, in ChannelsDemote, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "POST", "/v1/devices/{device}/channels/{channel}/admins/demote", in, options)
}

// Find public channels by words, or browse them.
func (g ChannelsAPI) Directory(ctx context.Context, in ChannelsDirectory, options ...Option) (Directory, error) {
	return call[Directory](ctx, g.c, "GET", "/v1/devices/{device}/channels/directory", in, options)
}

// Download the file of a message in a channel.
func (g ChannelsAPI) File(ctx context.Context, in ChannelsFile, options ...Option) (*http.Response, error) {
	return open(ctx, g.c, "GET", "/v1/devices/{device}/channels/{channel}/messages/{server_id}/file", in, options)
}

// Follow a channel.
func (g ChannelsAPI) Follow(ctx context.Context, in ChannelsFollow, options ...Option) (Channel, error) {
	return call[Channel](ctx, g.c, "POST", "/v1/devices/{device}/channels/{channel}/follow", in, options)
}

// List the followers of a channel this number runs.
func (g ChannelsAPI) Followers(ctx context.Context, in ChannelsFollowers, options ...Option) ([]Follower, error) {
	return call[[]Follower](ctx, g.c, "GET", "/v1/devices/{device}/channels/{channel}/followers", in, options)
}

// Read one channel.
func (g ChannelsAPI) Get(ctx context.Context, in ChannelsGet, options ...Option) (Channel, error) {
	return call[Channel](ctx, g.c, "GET", "/v1/devices/{device}/channels/{channel}", in, options)
}

// Allow a person to become an admin of a channel. Send them the answer with `messages.send_channel_admin_invite`.
func (g ChannelsAPI) InviteAdmin(ctx context.Context, in ChannelsInviteAdmin, options ...Option) (AdminInvite, error) {
	return call[AdminInvite](ctx, g.c, "POST", "/v1/devices/{device}/channels/{channel}/admins/invites", in, options)
}

// List the channels this number follows or owns.
func (g ChannelsAPI) List(ctx context.Context, in ChannelsList, options ...Option) ([]Channel, error) {
	return call[[]Channel](ctx, g.c, "GET", "/v1/devices/{device}/channels", in, options)
}

// Follow the views and reactions of a channel live, until you stop it.
func (g ChannelsAPI) Live(ctx context.Context, in ChannelsLive, options ...Option) (LiveChannel, error) {
	return call[LiveChannel](ctx, g.c, "POST", "/v1/devices/{device}/channels/{channel}/live", in, options)
}

// List the channels that are followed live.
func (g ChannelsAPI) LiveList(ctx context.Context, in ChannelsLiveList, options ...Option) ([]LiveChannel, error) {
	return call[[]LiveChannel](ctx, g.c, "GET", "/v1/devices/{device}/live-channels", in, options)
}

// Stop following a channel live.
func (g ChannelsAPI) LiveStop(ctx context.Context, in ChannelsLiveStop, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "DELETE", "/v1/devices/{device}/channels/{channel}/live", in, options)
}

// Read the messages of a channel, newest first.
func (g ChannelsAPI) Messages(ctx context.Context, in ChannelsMessages, options ...Option) ([]ChannelMessage, error) {
	return call[[]ChannelMessage](ctx, g.c, "GET", "/v1/devices/{device}/channels/{channel}/messages", in, options)
}

// Turn notifications of a channel off.
func (g ChannelsAPI) Mute(ctx context.Context, in ChannelsMute, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "POST", "/v1/devices/{device}/channels/{channel}/mute", in, options)
}

// Look at a channel behind a link without following it.
func (g ChannelsAPI) Preview(ctx context.Context, in ChannelsPreview, options ...Option) (Channel, error) {
	return call[Channel](ctx, g.c, "GET", "/v1/devices/{device}/channels/preview", in, options)
}

// React to a message in a channel. An empty emoji takes the reaction back.
func (g ChannelsAPI) React(ctx context.Context, in ChannelsReact, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "POST", "/v1/devices/{device}/channels/{channel}/messages/{server_id}/reaction", in, options)
}

// Remove the picture of a channel.
func (g ChannelsAPI) RemovePicture(ctx context.Context, in ChannelsRemovePicture, options ...Option) (Channel, error) {
	return call[Channel](ctx, g.c, "DELETE", "/v1/devices/{device}/channels/{channel}/picture", in, options)
}

// Count posts of a channel as seen by this number.
func (g ChannelsAPI) Seen(ctx context.Context, in ChannelsSeen, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "POST", "/v1/devices/{device}/channels/{channel}/seen", in, options)
}

// Change the picture of a channel.
func (g ChannelsAPI) SetPicture(ctx context.Context, in ChannelsSetPicture, options ...Option) (Channel, error) {
	return call[Channel](ctx, g.c, "PUT", "/v1/devices/{device}/channels/{channel}/picture", in, options)
}

// Give a channel to one of its admins.
func (g ChannelsAPI) Transfer(ctx context.Context, in ChannelsTransfer, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "POST", "/v1/devices/{device}/channels/{channel}/owner", in, options)
}

// Stop following a channel.
func (g ChannelsAPI) Unfollow(ctx context.Context, in ChannelsUnfollow, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "DELETE", "/v1/devices/{device}/channels/{channel}/follow", in, options)
}

// Take back such an invitation.
func (g ChannelsAPI) UninviteAdmin(ctx context.Context, in ChannelsUninviteAdmin, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "DELETE", "/v1/devices/{device}/channels/{channel}/admins/invites/{user}", in, options)
}

// Turn notifications of a channel on.
func (g ChannelsAPI) Unmute(ctx context.Context, in ChannelsUnmute, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "DELETE", "/v1/devices/{device}/channels/{channel}/mute", in, options)
}

// Change the name or description of a channel.
func (g ChannelsAPI) Update(ctx context.Context, in ChannelsUpdate, options ...Option) (Channel, error) {
	return call[Channel](ctx, g.c, "PATCH", "/v1/devices/{device}/channels/{channel}", in, options)
}

// ChatsAPI has the operations of the group chats.
type ChatsAPI struct{ c *Client }

// Archive a chat.
func (g ChatsAPI) Archive(ctx context.Context, in ChatsArchive, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "POST", "/v1/devices/{device}/chats/{chat}/archive", in, options)
}

// Archive, clear, delete or mark as read all chats, or those that fit. One call works for at most 20 seconds, and `next` says where the next one goes on.
func (g ChatsAPI) ChangeAll(ctx context.Context, in ChatsChangeAll, options ...Option) (AllChanged, error) {
	return call[AllChanged](ctx, g.c, "POST", "/v1/devices/{device}/chats/all", in, options)
}

// Remove the messages of a chat on all devices of this number.
func (g ChatsAPI) Clear(ctx context.Context, in ChatsClear, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "POST", "/v1/devices/{device}/chats/{chat}/clear", in, options)
}

// Delete a chat on all devices of this number.
func (g ChatsAPI) Delete(ctx context.Context, in ChatsDelete, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "DELETE", "/v1/devices/{device}/chats/{chat}", in, options)
}

// Set how long messages in a chat stay. 0 keeps them.
func (g ChatsAPI) Disappearing(ctx context.Context, in ChatsDisappearing, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "PUT", "/v1/devices/{device}/chats/{chat}/disappearing", in, options)
}

// Read one chat.
func (g ChatsAPI) Get(ctx context.Context, in ChatsGet, options ...Option) (Chat, error) {
	return call[Chat](ctx, g.c, "GET", "/v1/devices/{device}/chats/{chat}", in, options)
}

// List the chats with their newest message and the number of unread ones.
func (g ChatsAPI) List(ctx context.Context, in ChatsList, options ...Option) (Chats, error) {
	return call[Chats](ctx, g.c, "GET", "/v1/devices/{device}/chats", in, options)
}

// Ask the phone for older messages of a chat. They arrive within seconds, with a `history.received` event.
func (g ChatsAPI) LoadHistory(ctx context.Context, in ChatsLoadHistory, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "POST", "/v1/devices/{device}/chats/{chat}/history", in, options)
}

// Move a chat to the locked chats.
func (g ChatsAPI) Lock(ctx context.Context, in ChatsLock, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "POST", "/v1/devices/{device}/chats/{chat}/lock", in, options)
}

// Mute a chat, for ever or for a number of seconds.
func (g ChatsAPI) Mute(ctx context.Context, in ChatsMute, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "POST", "/v1/devices/{device}/chats/{chat}/mute", in, options)
}

// Pin a chat to the top.
func (g ChatsAPI) Pin(ctx context.Context, in ChatsPin, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "POST", "/v1/devices/{device}/chats/{chat}/pin", in, options)
}

// Mark a chat as read. Read receipts are a separate operation, `messages.read`.
func (g ChatsAPI) Read(ctx context.Context, in ChatsRead, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "DELETE", "/v1/devices/{device}/chats/{chat}/unread", in, options)
}

// Show that this number is typing or recording in a chat.
func (g ChatsAPI) Typing(ctx context.Context, in ChatsTyping, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "POST", "/v1/devices/{device}/chats/{chat}/typing", in, options)
}

// Take a chat out of the archive.
func (g ChatsAPI) Unarchive(ctx context.Context, in ChatsUnarchive, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "DELETE", "/v1/devices/{device}/chats/{chat}/archive", in, options)
}

// Take a chat out of the locked chats.
func (g ChatsAPI) Unlock(ctx context.Context, in ChatsUnlock, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "DELETE", "/v1/devices/{device}/chats/{chat}/lock", in, options)
}

// Unmute a chat.
func (g ChatsAPI) Unmute(ctx context.Context, in ChatsUnmute, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "DELETE", "/v1/devices/{device}/chats/{chat}/mute", in, options)
}

// Unpin a chat.
func (g ChatsAPI) Unpin(ctx context.Context, in ChatsUnpin, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "DELETE", "/v1/devices/{device}/chats/{chat}/pin", in, options)
}

// Mark a chat as unread.
func (g ChatsAPI) Unread(ctx context.Context, in ChatsUnread, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "POST", "/v1/devices/{device}/chats/{chat}/unread", in, options)
}

// ChatwootAPI has the operations of the group chatwoot.
type ChatwootAPI struct{ c *Client }

// Bring the messages of the last days to Chatwoot. Messages that are there already are left alone. It goes on after the answer.
func (g ChatwootAPI) BringHistory(ctx context.Context, in ChatwootBringHistory, options ...Option) (Progress, error) {
	return call[Progress](ctx, g.c, "POST", "/v1/devices/{device}/chatwoot/history", in, options)
}

// Connect a device to Chatwoot, or change the connection. Give url, account_id, token and gateway, and an inbox is made. Only the fields you send change. A new url clears the token.
func (g ChatwootAPI) Connect(ctx context.Context, in ChatwootConnect, options ...Option) (Connection, error) {
	return call[Connection](ctx, g.c, "PATCH", "/v1/devices/{device}/chatwoot", in, options)
}

// Disconnect a device from Chatwoot. The inbox and its conversations stay there.
func (g ChatwootAPI) Disconnect(ctx context.Context, in ChatwootDisconnect, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "DELETE", "/v1/devices/{device}/chatwoot", in, options)
}

// Read how a device is connected to Chatwoot.
func (g ChatwootAPI) Get(ctx context.Context, in ChatwootGet, options ...Option) (Connection, error) {
	return call[Connection](ctx, g.c, "GET", "/v1/devices/{device}/chatwoot", in, options)
}

// Read how far the messages from before are.
func (g ChatwootAPI) History(ctx context.Context, in ChatwootHistory, options ...Option) (Progress, error) {
	return call[Progress](ctx, g.c, "GET", "/v1/devices/{device}/chatwoot/history", in, options)
}

// List the devices that are connected to Chatwoot.
func (g ChatwootAPI) List(ctx context.Context, options ...Option) ([]Connection, error) {
	return call[[]Connection](ctx, g.c, "GET", "/v1/chatwoot", nil, options)
}

// CloudAPI has the operations of the group cloud.
type CloudAPI struct{ c *Client }

// Read what Meta counted for the official account: messages, conversations, costs or templates.
func (g CloudAPI) Analytics(ctx context.Context, in CloudAnalytics, options ...Option) (any, error) {
	return call[any](ctx, g.c, "GET", "/v1/devices/{device}/cloud/analytics", in, options)
}

// Change the name, the categories or the endpoint of a form.
func (g CloudAPI) ChangeFlow(ctx context.Context, in CloudChangeFlow, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "PATCH", "/v1/devices/{device}/cloud/flows/{flow}", in, options)
}

// Change the text behind a QR code. What is printed already goes on working.
func (g CloudAPI) ChangeQRCode(ctx context.Context, in CloudChangeQRCode, options ...Option) (CloudQrCode, error) {
	return call[CloudQrCode](ctx, g.c, "PATCH", "/v1/devices/{device}/cloud/qr-codes/{code}", in, options)
}

// Show or hide the catalog and the cart of an official number.
func (g CloudAPI) ChangeShop(ctx context.Context, in CloudChangeShop, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "PATCH", "/v1/devices/{device}/cloud/shop", in, options)
}

// Change a message template at Meta. It has to be approved again.
func (g CloudAPI) ChangeTemplate(ctx context.Context, in CloudChangeTemplate, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "PATCH", "/v1/devices/{device}/cloud/templates/{template}", in, options)
}

// Put a device on the official WhatsApp API of Meta in place of a linked phone. Sending, webhooks, bots and Chatwoot stay the same.
func (g CloudAPI) Connect(ctx context.Context, in CloudConnect, options ...Option) (CloudAccount, error) {
	return call[CloudAccount](ctx, g.c, "PUT", "/v1/devices/{device}/cloud", in, options)
}

// Copy forms from another official account of the same business into this one.
func (g CloudAPI) CopyFlows(ctx context.Context, in CloudCopyFlows, options ...Option) (any, error) {
	return call[any](ctx, g.c, "POST", "/v1/devices/{device}/cloud/flows/copy", in, options)
}

// Make a new form, empty, with its screens, or as a copy of another one.
func (g CloudAPI) CreateFlow(ctx context.Context, in CloudCreateFlow, options ...Option) (CloudMade, error) {
	return call[CloudMade](ctx, g.c, "POST", "/v1/devices/{device}/cloud/flows", in, options)
}

// Make a QR code and a link that open a chat with an official number, with a text already written.
func (g CloudAPI) CreateQRCode(ctx context.Context, in CloudCreateQRCode, options ...Option) (CloudQrCode, error) {
	return call[CloudQrCode](ctx, g.c, "POST", "/v1/devices/{device}/cloud/qr-codes", in, options)
}

// Hand a new message template to Meta for approval. The event `cloud.news` tells the outcome.
func (g CloudAPI) CreateTemplate(ctx context.Context, in CloudCreateTemplate, options ...Option) (CloudMade, error) {
	return call[CloudMade](ctx, g.c, "POST", "/v1/devices/{device}/cloud/templates", in, options)
}

// Delete a form that was never published.
func (g CloudAPI) DeleteFlow(ctx context.Context, in CloudDeleteFlow, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "DELETE", "/v1/devices/{device}/cloud/flows/{flow}", in, options)
}

// Delete a file at Meta before its 30 days are over.
func (g CloudAPI) DeleteMedia(ctx context.Context, in CloudDeleteMedia, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "DELETE", "/v1/devices/{device}/cloud/media/{media}", in, options)
}

// Delete a QR code of an official number. The printed code stops working.
func (g CloudAPI) DeleteQRCode(ctx context.Context, in CloudDeleteQRCode, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "DELETE", "/v1/devices/{device}/cloud/qr-codes/{code}", in, options)
}

// Delete a message template at Meta, in one language or in all.
func (g CloudAPI) DeleteTemplate(ctx context.Context, in CloudDeleteTemplate, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "DELETE", "/v1/devices/{device}/cloud/templates", in, options)
}

// Take the number off the official API at Meta, to use it in the WhatsApp app again.
func (g CloudAPI) Deregister(ctx context.Context, in CloudDeregister, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "POST", "/v1/devices/{device}/cloud/deregister", in, options)
}

// Take a device off the official API. Its chats stay, and it can be linked to a phone afterwards.
func (g CloudAPI) Disconnect(ctx context.Context, in CloudDisconnect, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "DELETE", "/v1/devices/{device}/cloud", in, options)
}

// Read one form, what is wrong with it, and a link that shows it in a browser.
func (g CloudAPI) Flow(ctx context.Context, in CloudFlow2, options ...Option) (CloudFlow, error) {
	return call[CloudFlow](ctx, g.c, "GET", "/v1/devices/{device}/cloud/flows/{flow}", in, options)
}

// Read the address where phones ask for the next screen of a form, and whether Meta has the key for it.
func (g CloudAPI) FlowEndpoint(ctx context.Context, in CloudFlowEndpoint, options ...Option) (FlowEndpoint, error) {
	return call[FlowEndpoint](ctx, g.c, "GET", "/v1/devices/{device}/cloud/flow-endpoint", in, options)
}

// Read the screens of a form, in Meta's Flow JSON.
func (g CloudAPI) FlowJson(ctx context.Context, in CloudFlowJson, options ...Option) (any, error) {
	return call[any](ctx, g.c, "GET", "/v1/devices/{device}/cloud/flows/{flow}/json", in, options)
}

// Read how the endpoint of a form does: requests, errors and how long an answer takes.
func (g CloudAPI) FlowMetrics(ctx context.Context, in CloudFlowMetrics, options ...Option) (any, error) {
	return call[any](ctx, g.c, "GET", "/v1/devices/{device}/cloud/flows/{flow}/metrics", in, options)
}

// List the forms (WhatsApp Flows) of the official account.
func (g CloudAPI) Flows(ctx context.Context, in CloudFlows, options ...Option) (CloudFlowPage, error) {
	return call[CloudFlowPage](ctx, g.c, "GET", "/v1/devices/{device}/cloud/flows", in, options)
}

// Read the official account of a device: the number as Meta sees it, its quality, and what is still to be done.
func (g CloudAPI) Get(ctx context.Context, in CloudGet, options ...Option) (CloudAccount, error) {
	return call[CloudAccount](ctx, g.c, "GET", "/v1/devices/{device}/cloud", in, options)
}

// Ask Meta's API anything else with the token of a device: users, credit lines, business details, and what is new there.
func (g CloudAPI) Graph(ctx context.Context, in CloudGraph, options ...Option) (any, error) {
	return call[any](ctx, g.c, "POST", "/v1/devices/{device}/cloud/graph", in, options)
}

// Read what Meta knows about a file it keeps.
func (g CloudAPI) Media(ctx context.Context, in CloudMedia2, options ...Option) (CloudMedia, error) {
	return call[CloudMedia](ctx, g.c, "GET", "/v1/devices/{device}/cloud/media/{media}", in, options)
}

// Download a file that Meta keeps. The files of messages are here already.
func (g CloudAPI) MediaFile(ctx context.Context, in CloudMediaFile, options ...Option) (*http.Response, error) {
	return open(ctx, g.c, "GET", "/v1/devices/{device}/cloud/media/{media}/file", in, options)
}

// List all phone numbers of the official account.
func (g CloudAPI) Numbers(ctx context.Context, in CloudNumbers, options ...Option) (CloudNumberPage, error) {
	return call[CloudNumberPage](ctx, g.c, "GET", "/v1/devices/{device}/cloud/numbers", in, options)
}

// Publish a form, so that it can be sent. Its screens cannot be changed afterwards.
func (g CloudAPI) PublishFlow(ctx context.Context, in CloudPublishFlow, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "POST", "/v1/devices/{device}/cloud/flows/{flow}/publish", in, options)
}

// Read one QR code of an official number.
func (g CloudAPI) QRCode(ctx context.Context, in CloudQRCode, options ...Option) (CloudQrCode, error) {
	return call[CloudQrCode](ctx, g.c, "GET", "/v1/devices/{device}/cloud/qr-codes/{code}", in, options)
}

// List the QR codes of an official number that open a chat with a text already written.
func (g CloudAPI) QRCodes(ctx context.Context, in CloudQRCodes, options ...Option) (CloudQrCodePage, error) {
	return call[CloudQrCodePage](ctx, g.c, "GET", "/v1/devices/{device}/cloud/qr-codes", in, options)
}

// Register the number for the official API, or once more after it was moved. Without this, it cannot send.
func (g CloudAPI) Register(ctx context.Context, in CloudRegister, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "POST", "/v1/devices/{device}/cloud/register", in, options)
}

// Let Meta send a code to the number, by SMS or by voice, to prove that it is yours.
func (g CloudAPI) RequestCode(ctx context.Context, in CloudRequestCode, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "POST", "/v1/devices/{device}/cloud/request-code", in, options)
}

// Retire a published form for good. Forms that were sent already cannot be opened any more.
func (g CloudAPI) RetireFlow(ctx context.Context, in CloudRetireFlow, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "POST", "/v1/devices/{device}/cloud/flows/{flow}/retire", in, options)
}

// Let WavePost open the sealed questions of forms and ask your own address for the next screen. It makes the key and gives it to Meta.
func (g CloudAPI) SetFlowEndpoint(ctx context.Context, in CloudSetFlowEndpoint, options ...Option) (FlowEndpoint, error) {
	return call[FlowEndpoint](ctx, g.c, "PUT", "/v1/devices/{device}/cloud/flow-endpoint", in, options)
}

// Replace the screens of a form that is not published. The answer lists what is wrong with them.
func (g CloudAPI) SetFlowJson(ctx context.Context, in CloudSetFlowJson, options ...Option) (CloudMade, error) {
	return call[CloudMade](ctx, g.c, "PUT", "/v1/devices/{device}/cloud/flows/{flow}/json", in, options)
}

// Set the PIN that Meta asks for when this number is registered again.
func (g CloudAPI) SetPin(ctx context.Context, in CloudSetPin, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "PUT", "/v1/devices/{device}/cloud/pin", in, options)
}

// Read whether people see the catalog and the cart of an official number.
func (g CloudAPI) Shop(ctx context.Context, in CloudShop2, options ...Option) (CloudShop, error) {
	return call[CloudShop](ctx, g.c, "GET", "/v1/devices/{device}/cloud/shop", in, options)
}

// Turn the code of Meta's sign-up window (Embedded Signup) into a token for `cloud.connect`.
func (g CloudAPI) SignUp(ctx context.Context, in CloudSignUp, options ...Option) (CloudToken, error) {
	return call[CloudToken](ctx, g.c, "POST", "/v1/cloud/sign-up", in, options)
}

// Read one message template at Meta.
func (g CloudAPI) Template(ctx context.Context, in CloudTemplate2, options ...Option) (CloudTemplate, error) {
	return call[CloudTemplate](ctx, g.c, "GET", "/v1/devices/{device}/cloud/templates/{template}", in, options)
}

// List the message templates at Meta and whether they are approved.
func (g CloudAPI) Templates(ctx context.Context, in CloudTemplates, options ...Option) (CloudTemplatePage, error) {
	return call[CloudTemplatePage](ctx, g.c, "GET", "/v1/devices/{device}/cloud/templates", in, options)
}

// Ask Meta what the token of a device may do and until when it works.
func (g CloudAPI) Token(ctx context.Context, in CloudToken2, options ...Option) (any, error) {
	return call[any](ctx, g.c, "GET", "/v1/devices/{device}/cloud/token", in, options)
}

// Put a file with Meta for 30 days, to name it in a template by its id. Other messages upload their files by themselves.
func (g CloudAPI) UploadMedia(ctx context.Context, in CloudUploadMedia, options ...Option) (CloudMedia, error) {
	return call[CloudMedia](ctx, g.c, "POST", "/v1/devices/{device}/cloud/media", in, options)
}

// Prove that the number is yours with the code that came by SMS or by voice.
func (g CloudAPI) VerifyCode(ctx context.Context, in CloudVerifyCode, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "POST", "/v1/devices/{device}/cloud/verify-code", in, options)
}

// CodesAPI has the operations of the group codes.
type CodesAPI struct{ c *Client }

// Ask whether a person typed the right login code. It works once, and five wrong tries end it.
func (g CodesAPI) Check(ctx context.Context, in CodesCheck, options ...Option) (CodeChecked, error) {
	return call[CodeChecked](ctx, g.c, "POST", "/v1/devices/{device}/codes/check", in, options)
}

// Send a login code. WavePost makes it, and your app never has to keep it.
func (g CodesAPI) Send(ctx context.Context, in CodesSend, options ...Option) (CodeSent, error) {
	return call[CodeSent](ctx, g.c, "POST", "/v1/devices/{device}/codes", in, options)
}

// CommunitiesAPI has the operations of the group communities.
type CommunitiesAPI struct{ c *Client }

// Add people to a community. They land in its announcement group.
func (g CommunitiesAPI) Add(ctx context.Context, in CommunitiesAdd, options ...Option) ([]Change, error) {
	return call[[]Change](ctx, g.c, "POST", "/v1/devices/{device}/communities/{community}/participants", in, options)
}

// Close a community. Its groups stay.
func (g CommunitiesAPI) Close(ctx context.Context, in CommunitiesClose, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "DELETE", "/v1/devices/{device}/communities/{community}", in, options)
}

// Create a community.
func (g CommunitiesAPI) Create(ctx context.Context, in CommunitiesCreate, options ...Option) (Group, error) {
	return call[Group](ctx, g.c, "POST", "/v1/devices/{device}/communities", in, options)
}

// Take the admin rights of a community from people.
func (g CommunitiesAPI) Demote(ctx context.Context, in CommunitiesDemote, options ...Option) ([]Change, error) {
	return call[[]Change](ctx, g.c, "POST", "/v1/devices/{device}/communities/{community}/admins/demote", in, options)
}

// List the groups of a community.
func (g CommunitiesAPI) Groups(ctx context.Context, in CommunitiesGroups, options ...Option) ([]Group, error) {
	return call[[]Group](ctx, g.c, "GET", "/v1/devices/{device}/communities/{community}/groups", in, options)
}

// Join a group of a community this number is in.
func (g CommunitiesAPI) JoinGroup(ctx context.Context, in CommunitiesJoinGroup, options ...Option) (Group, error) {
	return call[Group](ctx, g.c, "POST", "/v1/devices/{device}/communities/{community}/groups/{group}/join", in, options)
}

// Move existing groups into a community.
func (g CommunitiesAPI) Link(ctx context.Context, in CommunitiesLink, options ...Option) (Linked, error) {
	return call[Linked](ctx, g.c, "POST", "/v1/devices/{device}/communities/{community}/groups", in, options)
}

// List the communities this number is in.
func (g CommunitiesAPI) List(ctx context.Context, in CommunitiesList, options ...Option) ([]Group, error) {
	return call[[]Group](ctx, g.c, "GET", "/v1/devices/{device}/communities", in, options)
}

// List everyone in the groups of a community.
func (g CommunitiesAPI) Participants(ctx context.Context, in CommunitiesParticipants, options ...Option) ([]Participant, error) {
	return call[[]Participant](ctx, g.c, "GET", "/v1/devices/{device}/communities/{community}/participants", in, options)
}

// Make people admins of a community.
func (g CommunitiesAPI) Promote(ctx context.Context, in CommunitiesPromote, options ...Option) ([]Change, error) {
	return call[[]Change](ctx, g.c, "POST", "/v1/devices/{device}/communities/{community}/admins", in, options)
}

// Remove people from a community and all its groups.
func (g CommunitiesAPI) Remove(ctx context.Context, in CommunitiesRemove, options ...Option) ([]Change, error) {
	return call[[]Change](ctx, g.c, "POST", "/v1/devices/{device}/communities/{community}/participants/remove", in, options)
}

// Take groups out of a community.
func (g CommunitiesAPI) Unlink(ctx context.Context, in CommunitiesUnlink, options ...Option) (Linked, error) {
	return call[Linked](ctx, g.c, "POST", "/v1/devices/{device}/communities/{community}/groups/unlink", in, options)
}

// ContactsAPI has the operations of the group contacts.
type ContactsAPI struct{ c *Client }

// Block a person.
func (g ContactsAPI) Block(ctx context.Context, in ContactsBlock, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "POST", "/v1/devices/{device}/contacts/{contact}/block", in, options)
}

// List the blocked people.
func (g ContactsAPI) Blocked(ctx context.Context, in ContactsBlocked, options ...Option) ([]Blocked, error) {
	return call[[]Blocked](ctx, g.c, "GET", "/v1/devices/{device}/blocks", in, options)
}

// Find a person by WhatsApp username.
func (g ContactsAPI) ByUsername(ctx context.Context, in ContactsByUsername, options ...Option) (Found2, error) {
	return call[Found2](ctx, g.c, "GET", "/v1/devices/{device}/usernames/{username}", in, options)
}

// Check which numbers are on WhatsApp.
func (g ContactsAPI) Check(ctx context.Context, in ContactsCheck, options ...Option) ([]Checked2, error) {
	return call[[]Checked2](ctx, g.c, "POST", "/v1/devices/{device}/contacts/check", in, options)
}

// Erase everything stored here about a person, also in the search index and in the log of your webhooks. Their wish to get no bulk messages stays, and so does what is on phones.
func (g ContactsAPI) Erase(ctx context.Context, in ContactsErase, options ...Option) (Erased, error) {
	return call[Erased](ctx, g.c, "DELETE", "/v1/devices/{device}/contacts/{contact}/data", in, options)
}

// Everything stored about a person: messages, reactions, votes and calls. For somebody who asks for their data.
func (g ContactsAPI) Export(ctx context.Context, in ContactsExport, options ...Option) (Dossier, error) {
	return call[Dossier](ctx, g.c, "GET", "/v1/devices/{device}/contacts/{contact}/data", in, options)
}

// Read what is stored about a person. `contacts.info` asks WhatsApp instead.
func (g ContactsAPI) Get(ctx context.Context, in ContactsGet, options ...Option) (Contact, error) {
	return call[Contact](ctx, g.c, "GET", "/v1/devices/{device}/contacts/{contact}", in, options)
}

// Read what WhatsApp shows about a person: about text, business name and devices.
func (g ContactsAPI) Info(ctx context.Context, in ContactsInfo, options ...Option) (PersonAnswer, error) {
	return call[PersonAnswer](ctx, g.c, "GET", "/v1/devices/{device}/contacts/{contact}/info", in, options)
}

// List the people this device knows by name, from the phone's address book and from chats.
func (g ContactsAPI) List(ctx context.Context, in ContactsList, options ...Option) (Contacts, error) {
	return call[Contacts](ctx, g.c, "GET", "/v1/devices/{device}/contacts", in, options)
}

// Hide the statuses of a person.
func (g ContactsAPI) MuteStatus(ctx context.Context, in ContactsMuteStatus, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "POST", "/v1/devices/{device}/contacts/{contact}/status-mute", in, options)
}

// Read the address of a person's profile picture.
func (g ContactsAPI) Picture(ctx context.Context, in ContactsPicture, options ...Option) (Picture, error) {
	return call[Picture](ctx, g.c, "GET", "/v1/devices/{device}/contacts/{contact}/picture", in, options)
}

// Ask whether a person is online now, or when they last were. WhatsApp answers this only to a number that shows as online itself, so this number shows as online for that moment.
func (g ContactsAPI) Presence(ctx context.Context, in ContactsPresence, options ...Option) (Seen, error) {
	return call[Seen](ctx, g.c, "GET", "/v1/devices/{device}/contacts/{contact}/presence", in, options)
}

// Remove a person from the address book of this number.
func (g ContactsAPI) Remove(ctx context.Context, in ContactsRemove, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "DELETE", "/v1/devices/{device}/contacts/{contact}", in, options)
}

// Report a person to WhatsApp as spam, with their newest message as the proof. `contacts.block` blocks them as well.
func (g ContactsAPI) Report(ctx context.Context, in ContactsReport, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "POST", "/v1/devices/{device}/contacts/{contact}/report", in, options)
}

// Save a person in the address book of this number.
func (g ContactsAPI) Save(ctx context.Context, in ContactsSave, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "PUT", "/v1/devices/{device}/contacts/{contact}", in, options)
}

// Keep your own fields about a person, such as a customer number. They stay on this server, come with every message of this person in your webhooks, and the list of contacts can be searched by them.
func (g ContactsAPI) SetFields(ctx context.Context, in ContactsSetFields, options ...Option) (AllFields, error) {
	return call[AllFields](ctx, g.c, "PATCH", "/v1/devices/{device}/contacts/{contact}/fields", in, options)
}

// Write a note about a person. It stays on this server.
func (g ContactsAPI) SetNote(ctx context.Context, in ContactsSetNote, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "PUT", "/v1/devices/{device}/contacts/{contact}/note", in, options)
}

// Unblock a person.
func (g ContactsAPI) Unblock(ctx context.Context, in ContactsUnblock, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "DELETE", "/v1/devices/{device}/contacts/{contact}/block", in, options)
}

// Show the statuses of a person again.
func (g ContactsAPI) UnmuteStatus(ctx context.Context, in ContactsUnmuteStatus, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "DELETE", "/v1/devices/{device}/contacts/{contact}/status-mute", in, options)
}

// Stop following when a person is online.
func (g ContactsAPI) Unwatch(ctx context.Context, in ContactsUnwatch, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "DELETE", "/v1/devices/{device}/contacts/{contact}/watch", in, options)
}

// Follow when a person is online, told as `presence` events while your number shows as online too.
func (g ContactsAPI) Watch(ctx context.Context, in ContactsWatch, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "POST", "/v1/devices/{device}/contacts/{contact}/watch", in, options)
}

// DevicesAPI has the operations of the group devices.
type DevicesAPI struct{ c *Client }

// Pass on what the browser answered to the passkey challenge.
func (g DevicesAPI) AnswerPasskey(ctx context.Context, in DevicesAnswerPasskey, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "POST", "/v1/devices/{device}/passkey", in, options)
}

// Read the bucket that gets a copy of the files of one device.
func (g DevicesAPI) Bucket(ctx context.Context, in DevicesBucket, options ...Option) (OwnBucket, error) {
	return call[OwnBucket](ctx, g.c, "GET", "/v1/devices/{device}/bucket", in, options)
}

// Change how a device behaves. Only the fields you send change.
func (g DevicesAPI) ChangeSettings(ctx context.Context, in DevicesChangeSettings, options ...Option) (DeviceSettings, error) {
	return call[DeviceSettings](ctx, g.c, "PATCH", "/v1/devices/{device}/settings", in, options)
}

// Check whether WhatsApp can be reached through a proxy, and from which address and country it leaves.
func (g DevicesAPI) CheckProxy(ctx context.Context, in DevicesCheckProxy, options ...Option) (Checked, error) {
	return call[Checked](ctx, g.c, "POST", "/v1/devices/{device}/proxy/check", in, options)
}

// Confirm that the phone shows the same code.
func (g DevicesAPI) ConfirmPasskey(ctx context.Context, in DevicesConfirmPasskey, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "POST", "/v1/devices/{device}/passkey/confirm", in, options)
}

// Add a device. Link a number to it with the QR code or a pairing code.
func (g DevicesAPI) Create(ctx context.Context, in DevicesCreate, options ...Option) (Device, error) {
	return call[Device](ctx, g.c, "POST", "/v1/devices", in, options)
}

// Log a device out and delete it with its messages.
func (g DevicesAPI) Delete(ctx context.Context, in DevicesDelete, options ...Option) (Unlinked, error) {
	return call[Unlinked](ctx, g.c, "DELETE", "/v1/devices/{device}", in, options)
}

// End the link for linking before its time.
func (g DevicesAPI) EndLinkPage(ctx context.Context, in DevicesEndLinkPage, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "DELETE", "/v1/devices/{device}/link-page", in, options)
}

// Put one number into one sealed file, with its keys, messages and settings, to go on with it on another server.
func (g DevicesAPI) Export(ctx context.Context, in DevicesExport, options ...Option) (*http.Response, error) {
	return open(ctx, g.c, "POST", "/v1/devices/{device}/export", in, options)
}

// Read one device, or wait until it is connected.
func (g DevicesAPI) Get(ctx context.Context, in DevicesGet, options ...Option) (Device, error) {
	return call[Device](ctx, g.c, "GET", "/v1/devices/{device}", in, options)
}

// Read how a number is doing, in words: the connection, a restriction, what failed, how many people answer, and what to do about it.
func (g DevicesAPI) Health(ctx context.Context, in DevicesHealth, options ...Option) (Condition, error) {
	return call[Condition](ctx, g.c, "GET", "/v1/devices/{device}/health", in, options)
}

// Bring in one number from a file of `devices.export`. It goes on without a new QR code.
func (g DevicesAPI) Import(ctx context.Context, in DevicesImport, options ...Option) (Carried, error) {
	return call[Carried](ctx, g.c, "POST", "/v1/devices/import", in, options)
}

// Read until when the link for linking works, how many tries are left and whether a number was linked with it.
func (g DevicesAPI) LinkPage(ctx context.Context, in DevicesLinkPage, options ...Option) (LinkPage, error) {
	return call[LinkPage](ctx, g.c, "GET", "/v1/devices/{device}/link-page", in, options)
}

// List the devices and how each one is doing.
func (g DevicesAPI) List(ctx context.Context, in DevicesList, options ...Option) ([]Device, error) {
	return call[[]Device](ctx, g.c, "GET", "/v1/devices", in, options)
}

// Read the last warnings and errors about one device, newest first. `server.log` has those of the whole server.
func (g DevicesAPI) Log(ctx context.Context, in DevicesLog, options ...Option) ([]Line, error) {
	return call[[]Line](ctx, g.c, "GET", "/v1/devices/{device}/log", in, options)
}

// Unlink the number and keep the device.
func (g DevicesAPI) Logout(ctx context.Context, in DevicesLogout, options ...Option) (Unlinked, error) {
	return call[Unlinked](ctx, g.c, "POST", "/v1/devices/{device}/logout", in, options)
}

// Make a link that somebody opens to link their own number here, without a key. It works once, and a new one ends the one before it.
func (g DevicesAPI) MakeLinkPage(ctx context.Context, in DevicesMakeLinkPage, options ...Option) (LinkPage, error) {
	return call[LinkPage](ctx, g.c, "POST", "/v1/devices/{device}/link-page", in, options)
}

// Ask WhatsApp how many new chats this number may still start, and whether and until when it refuses them.
func (g DevicesAPI) NewChatLimit(ctx context.Context, in DevicesNewChatLimit, options ...Option) (NewChatLimit, error) {
	return call[NewChatLimit](ctx, g.c, "GET", "/v1/devices/{device}/new-chat-limit", in, options)
}

// See how many new people a number wrote to each day, how many answered, and when WhatsApp held it back.
func (g DevicesAPI) NewChats(ctx context.Context, in DevicesNewChats, options ...Option) (NewChats, error) {
	return call[NewChats](ctx, g.c, "GET", "/v1/devices/{device}/new-chats", in, options)
}

// Get a code to type on the phone instead of scanning.
func (g DevicesAPI) PairCode(ctx context.Context, in DevicesPairCode, options ...Option) (PairCode, error) {
	return call[PairCode](ctx, g.c, "POST", "/v1/devices/{device}/pair-code", in, options)
}

// Read whether linking waits for a passkey, with the challenge for the browser.
func (g DevicesAPI) Passkey(ctx context.Context, in DevicesPasskey, options ...Option) (PasskeyStep, error) {
	return call[PasskeyStep](ctx, g.c, "GET", "/v1/devices/{device}/passkey", in, options)
}

// Read which proxy a device goes through.
func (g DevicesAPI) Proxy(ctx context.Context, in DevicesProxy, options ...Option) (ProxyInfo, error) {
	return call[ProxyInfo](ctx, g.c, "GET", "/v1/devices/{device}/proxy", in, options)
}

// Find the numbers nobody used for some days, and delete them with their messages when you say so.
func (g DevicesAPI) Purge(ctx context.Context, in DevicesPurge, options ...Option) (Purged, error) {
	return call[Purged](ctx, g.c, "POST", "/v1/devices/purge", in, options)
}

// Get the QR code that links a number to this device.
func (g DevicesAPI) QR(ctx context.Context, in DevicesQR, options ...Option) (Scan, error) {
	return call[Scan](ctx, g.c, "GET", "/v1/devices/{device}/qr", in, options)
}

// Close the connection to WhatsApp and open a new one.
func (g DevicesAPI) Reconnect(ctx context.Context, in DevicesReconnect, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "POST", "/v1/devices/{device}/reconnect", in, options)
}

// Stop copying files into the bucket of one device. What is there stays there.
func (g DevicesAPI) RemoveBucket(ctx context.Context, in DevicesRemoveBucket, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "DELETE", "/v1/devices/{device}/bucket", in, options)
}

// Fetch the chats, contacts, labels and settings of the phone again, when they went out of step.
func (g DevicesAPI) Resync(ctx context.Context, in DevicesResync, options ...Option) (Resynced, error) {
	return call[Resynced](ctx, g.c, "POST", "/v1/devices/{device}/resync", in, options)
}

// Copy every file of one device into a bucket of its own (Amazon S3, MinIO, R2). It is tried before it is kept.
func (g DevicesAPI) SetBucket(ctx context.Context, in DevicesSetBucket, options ...Option) (OwnBucket, error) {
	return call[OwnBucket](ctx, g.c, "PUT", "/v1/devices/{device}/bucket", in, options)
}

// Give a device its own proxy, or take it away. A connected device connects again.
func (g DevicesAPI) SetProxy(ctx context.Context, in DevicesSetProxy, options ...Option) (ProxyInfo, error) {
	return call[ProxyInfo](ctx, g.c, "PUT", "/v1/devices/{device}/proxy", in, options)
}

// Change the device's own webhook. An empty url turns it off. A new url clears the secret and headers unless you send them too.
func (g DevicesAPI) SetWebhook(ctx context.Context, in DevicesSetWebhook, options ...Option) (Webhook, error) {
	return call[Webhook](ctx, g.c, "PATCH", "/v1/devices/{device}/webhook", in, options)
}

// Read how a device behaves: pace, opt-out words, calls and what it ignores.
func (g DevicesAPI) Settings(ctx context.Context, in DevicesSettings, options ...Option) (DeviceSettings, error) {
	return call[DeviceSettings](ctx, g.c, "GET", "/v1/devices/{device}/settings", in, options)
}

// Connect a stopped device again.
func (g DevicesAPI) Start(ctx context.Context, in DevicesStart, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "POST", "/v1/devices/{device}/start", in, options)
}

// Start several devices in one step, one after another.
func (g DevicesAPI) StartMany(ctx context.Context, in DevicesStartMany, options ...Option) ([]Switched, error) {
	return call[[]Switched](ctx, g.c, "POST", "/v1/devices/start", in, options)
}

// Count the messages of one number, or of one chat: by day or hour, by kind, and who writes most.
func (g DevicesAPI) Stats(ctx context.Context, in DevicesStats, options ...Option) (Stats, error) {
	return call[Stats](ctx, g.c, "GET", "/v1/devices/{device}/stats", in, options)
}

// Close the connection and leave the device stopped, also after a restart. The number stays linked, and messages wait until it is started.
func (g DevicesAPI) Stop(ctx context.Context, in DevicesStop, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "POST", "/v1/devices/{device}/stop", in, options)
}

// Stop several devices in one step. They stay linked, and messages wait until they are started.
func (g DevicesAPI) StopMany(ctx context.Context, in DevicesStopMany, options ...Option) ([]Switched, error) {
	return call[[]Switched](ctx, g.c, "POST", "/v1/devices/stop", in, options)
}

// List the tags of your devices, and which device has which. `devices.change_settings` sets them.
func (g DevicesAPI) Tags(ctx context.Context, options ...Option) ([]Tag, error) {
	return call[[]Tag](ctx, g.c, "GET", "/v1/tags", nil, options)
}

// Test a number: it sends a message to itself, which deletes itself again. When WhatsApp does not answer, the connection is opened anew.
func (g DevicesAPI) Test(ctx context.Context, in DevicesTest, options ...Option) (SelfTest, error) {
	return call[SelfTest](ctx, g.c, "POST", "/v1/devices/{device}/test", in, options)
}

// Write, read and remove a small file in the bucket of one device.
func (g DevicesAPI) TestBucket(ctx context.Context, in DevicesTestBucket, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "POST", "/v1/devices/{device}/bucket/test", in, options)
}

// Read the device's own webhook.
func (g DevicesAPI) Webhook(ctx context.Context, in DevicesWebhook, options ...Option) (Webhook, error) {
	return call[Webhook](ctx, g.c, "GET", "/v1/devices/{device}/webhook", in, options)
}

// EventsAPI has the operations of the group events.
type EventsAPI struct{ c *Client }

// Read what happened since the last event you know, or wait for the next one. The live stream is at `/v1/events`.
func (g EventsAPI) List(ctx context.Context, in EventsList, options ...Option) ([]Event, error) {
	return call[[]Event](ctx, g.c, "GET", "/v1/events/log", in, options)
}

// FollowUpsAPI has the operations of the group follow_ups.
type FollowUpsAPI struct{ c *Client }

// Write a follow-up: a few messages that go out one after the other until the person answers.
func (g FollowUpsAPI) Create(ctx context.Context, in FollowUpsCreate, options ...Option) (FollowUp, error) {
	return call[FollowUp](ctx, g.c, "POST", "/v1/devices/{device}/follow-ups", in, options)
}

// Delete a follow-up. Nobody gets the rest of it.
func (g FollowUpsAPI) Delete(ctx context.Context, in FollowUpsDelete, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "DELETE", "/v1/devices/{device}/follow-ups/{id}", in, options)
}

// Read one follow-up.
func (g FollowUpsAPI) Get(ctx context.Context, in FollowUpsGet, options ...Option) (FollowUp, error) {
	return call[FollowUp](ctx, g.c, "GET", "/v1/devices/{device}/follow-ups/{id}", in, options)
}

// List the follow-ups with how many people answered.
func (g FollowUpsAPI) List(ctx context.Context, in FollowUpsList, options ...Option) ([]FollowUp, error) {
	return call[[]FollowUp](ctx, g.c, "GET", "/v1/devices/{device}/follow-ups", in, options)
}

// List the people of a follow-up and where each one stands, newest first.
func (g FollowUpsAPI) People(ctx context.Context, in FollowUpsPeople, options ...Option) ([]FollowUpPerson, error) {
	return call[[]FollowUpPerson](ctx, g.c, "GET", "/v1/devices/{device}/follow-ups/{id}/people", in, options)
}

// Start a follow-up for one or more people. It ends for each as soon as they answer.
func (g FollowUpsAPI) Start(ctx context.Context, in FollowUpsStart, options ...Option) (FollowUpStarted, error) {
	return call[FollowUpStarted](ctx, g.c, "POST", "/v1/devices/{device}/follow-ups/{id}/start", in, options)
}

// End a follow-up for some people, or for everyone who still waits.
func (g FollowUpsAPI) Stop(ctx context.Context, in FollowUpsStop, options ...Option) (Ended, error) {
	return call[Ended](ctx, g.c, "POST", "/v1/devices/{device}/follow-ups/{id}/stop", in, options)
}

// Change a follow-up. People in the middle of it go on with the new messages.
func (g FollowUpsAPI) Update(ctx context.Context, in FollowUpsUpdate, options ...Option) (FollowUp, error) {
	return call[FollowUp](ctx, g.c, "PATCH", "/v1/devices/{device}/follow-ups/{id}", in, options)
}

// GroupsAPI has the operations of the group groups.
type GroupsAPI struct{ c *Client }

// Add people to a group.
func (g GroupsAPI) Add(ctx context.Context, in GroupsAdd, options ...Option) ([]Change, error) {
	return call[[]Change](ctx, g.c, "POST", "/v1/devices/{device}/groups/{group}/participants", in, options)
}

// Let people in who asked to join a group.
func (g GroupsAPI) Approve(ctx context.Context, in GroupsApprove, options ...Option) ([]Change, error) {
	return call[[]Change](ctx, g.c, "POST", "/v1/devices/{device}/groups/{group}/requests/approve", in, options)
}

// Create a group. Whoever could not be added is named in `not_added`.
func (g GroupsAPI) Create(ctx context.Context, in GroupsCreate, options ...Option) (Group, error) {
	return call[Group](ctx, g.c, "POST", "/v1/devices/{device}/groups", in, options)
}

// Take the admin role from people in a group.
func (g GroupsAPI) Demote(ctx context.Context, in GroupsDemote, options ...Option) ([]Change, error) {
	return call[[]Change](ctx, g.c, "POST", "/v1/devices/{device}/groups/{group}/participants/demote", in, options)
}

// Change the description of a group. Leave the text empty to remove it.
func (g GroupsAPI) Describe(ctx context.Context, in GroupsDescribe, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "PUT", "/v1/devices/{device}/groups/{group}/description", in, options)
}

// Read one group with its participants and settings.
func (g GroupsAPI) Get(ctx context.Context, in GroupsGet, options ...Option) (Group, error) {
	return call[Group](ctx, g.c, "GET", "/v1/devices/{device}/groups/{group}", in, options)
}

// Read the invite link of a group.
func (g GroupsAPI) Invite(ctx context.Context, in GroupsInvite, options ...Option) (Invite, error) {
	return call[Invite](ctx, g.c, "GET", "/v1/devices/{device}/groups/{group}/invite", in, options)
}

// Join a group with an invite link.
func (g GroupsAPI) Join(ctx context.Context, in GroupsJoin, options ...Option) (Joined, error) {
	return call[Joined](ctx, g.c, "POST", "/v1/devices/{device}/groups/join", in, options)
}

// Join a group with a private invitation that an admin sent to this number.
func (g GroupsAPI) JoinPrivate(ctx context.Context, in GroupsJoinPrivate, options ...Option) (Joined, error) {
	return call[Joined](ctx, g.c, "POST", "/v1/devices/{device}/groups/join-private", in, options)
}

// Leave a group.
func (g GroupsAPI) Leave(ctx context.Context, in GroupsLeave, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "POST", "/v1/devices/{device}/groups/{group}/leave", in, options)
}

// List the groups this number is in.
func (g GroupsAPI) List(ctx context.Context, in GroupsList, options ...Option) ([]Group, error) {
	return call[[]Group](ctx, g.c, "GET", "/v1/devices/{device}/groups", in, options)
}

// Set the label that members see next to this number in a group.
func (g GroupsAPI) MemberLabel(ctx context.Context, in GroupsMemberLabel, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "PUT", "/v1/devices/{device}/groups/{group}/member-label", in, options)
}

// Download the members of a group as a table: phone, name, role, label, username and id.
func (g GroupsAPI) MembersFile(ctx context.Context, in GroupsMembersFile, options ...Option) (*http.Response, error) {
	return open(ctx, g.c, "GET", "/v1/devices/{device}/groups/{group}/members.csv", in, options)
}

// Read the address of a group's picture.
func (g GroupsAPI) Picture(ctx context.Context, in GroupsPicture, options ...Option) (Picture, error) {
	return call[Picture](ctx, g.c, "GET", "/v1/devices/{device}/groups/{group}/picture", in, options)
}

// Look at a group behind an invite link without joining it.
func (g GroupsAPI) Preview(ctx context.Context, in GroupsPreview, options ...Option) (Group, error) {
	return call[Group](ctx, g.c, "GET", "/v1/devices/{device}/groups/preview", in, options)
}

// Make people admin of a group.
func (g GroupsAPI) Promote(ctx context.Context, in GroupsPromote, options ...Option) ([]Change, error) {
	return call[[]Change](ctx, g.c, "POST", "/v1/devices/{device}/groups/{group}/participants/promote", in, options)
}

// Refuse people who asked to join a group.
func (g GroupsAPI) Reject(ctx context.Context, in GroupsReject, options ...Option) ([]Change, error) {
	return call[[]Change](ctx, g.c, "POST", "/v1/devices/{device}/groups/{group}/requests/reject", in, options)
}

// Remove people from a group.
func (g GroupsAPI) Remove(ctx context.Context, in GroupsRemove, options ...Option) ([]Change, error) {
	return call[[]Change](ctx, g.c, "POST", "/v1/devices/{device}/groups/{group}/participants/remove", in, options)
}

// Remove the picture of a group.
func (g GroupsAPI) RemovePicture(ctx context.Context, in GroupsRemovePicture, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "DELETE", "/v1/devices/{device}/groups/{group}/picture", in, options)
}

// Rename a group.
func (g GroupsAPI) Rename(ctx context.Context, in GroupsRename, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "PUT", "/v1/devices/{device}/groups/{group}/name", in, options)
}

// Report messages to the admins of a group.
func (g GroupsAPI) Report(ctx context.Context, in GroupsReport, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "POST", "/v1/devices/{device}/groups/{group}/reports", in, options)
}

// Report a group to WhatsApp, with its newest message as the proof.
func (g GroupsAPI) ReportToWhatsapp(ctx context.Context, in GroupsReportToWhatsapp, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "POST", "/v1/devices/{device}/groups/{group}/report-to-whatsapp", in, options)
}

// List the messages that members reported to the admins.
func (g GroupsAPI) Reports(ctx context.Context, in GroupsReports, options ...Option) ([]Report, error) {
	return call[[]Report](ctx, g.c, "GET", "/v1/devices/{device}/groups/{group}/reports", in, options)
}

// List the people who asked to join a group.
func (g GroupsAPI) Requests(ctx context.Context, in GroupsRequests, options ...Option) ([]JoinRequest, error) {
	return call[[]JoinRequest](ctx, g.c, "GET", "/v1/devices/{device}/groups/{group}/requests", in, options)
}

// Replace the invite link of a group. The old link stops working.
func (g GroupsAPI) ResetInvite(ctx context.Context, in GroupsResetInvite, options ...Option) (Invite, error) {
	return call[Invite](ctx, g.c, "POST", "/v1/devices/{device}/groups/{group}/invite/reset", in, options)
}

// Change the picture of a group.
func (g GroupsAPI) SetPicture(ctx context.Context, in GroupsSetPicture, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "PUT", "/v1/devices/{device}/groups/{group}/picture", in, options)
}

// Change the settings of a group. Only the fields you send change.
func (g GroupsAPI) Settings(ctx context.Context, in GroupsSettings, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "PATCH", "/v1/devices/{device}/groups/{group}/settings", in, options)
}

// Count what each member of a group wrote, when each wrote last, and who stays silent.
func (g GroupsAPI) Stats(ctx context.Context, in GroupsStats, options ...Option) (GroupStats, error) {
	return call[GroupStats](ctx, g.c, "GET", "/v1/devices/{device}/groups/{group}/stats", in, options)
}

// IncomingAPI has the operations of the group incoming.
type IncomingAPI struct{ c *Client }

// Get an address that a shop, a form or a monitor calls. What it sends, as JSON or a form, becomes a message.
func (g IncomingAPI) Create(ctx context.Context, in IncomingCreate, options ...Option) (Incoming, error) {
	return call[Incoming](ctx, g.c, "POST", "/v1/devices/{device}/incoming", in, options)
}

// Remove an incoming webhook. Its address stops working.
func (g IncomingAPI) Delete(ctx context.Context, in IncomingDelete, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "DELETE", "/v1/devices/{device}/incoming/{id}", in, options)
}

// Read one incoming webhook, with its newest 10 calls and the fields they brought.
func (g IncomingAPI) Get(ctx context.Context, in IncomingGet, options ...Option) (Incoming, error) {
	return call[Incoming](ctx, g.c, "GET", "/v1/devices/{device}/incoming/{id}", in, options)
}

// List the addresses that turn a call into a message.
func (g IncomingAPI) List(ctx context.Context, in IncomingList, options ...Option) ([]Incoming, error) {
	return call[[]Incoming](ctx, g.c, "GET", "/v1/devices/{device}/incoming", in, options)
}

// Get a new address for an incoming webhook. The old one stops at once.
func (g IncomingAPI) Renew(ctx context.Context, in IncomingRenew, options ...Option) (Incoming, error) {
	return call[Incoming](ctx, g.c, "POST", "/v1/devices/{device}/incoming/{id}/address", in, options)
}

// Try an incoming webhook with fields of your choice. It sends a real message.
func (g IncomingAPI) Test(ctx context.Context, in IncomingTest, options ...Option) (IncomingTried, error) {
	return call[IncomingTried](ctx, g.c, "POST", "/v1/devices/{device}/incoming/{id}/test", in, options)
}

// Change an incoming webhook. Its address stays, and only the fields you send change.
func (g IncomingAPI) Update(ctx context.Context, in IncomingUpdate, options ...Option) (Incoming, error) {
	return call[Incoming](ctx, g.c, "PATCH", "/v1/devices/{device}/incoming/{id}", in, options)
}

// KeysAPI has the operations of the group keys.
type KeysAPI struct{ c *Client }

// Change the name, permissions, devices, end, limits, addresses or pace of an API key. Its secret stays.
func (g KeysAPI) Change(ctx context.Context, in KeysChange, options ...Option) (Key, error) {
	return call[Key](ctx, g.c, "PATCH", "/v1/keys/{id}", in, options)
}

// Create an API key with its own permissions and devices.
func (g KeysAPI) Create(ctx context.Context, in KeysCreate, options ...Option) (NewKey, error) {
	return call[NewKey](ctx, g.c, "POST", "/v1/keys", in, options)
}

// List the API keys. Their secrets are not stored.
func (g KeysAPI) List(ctx context.Context, options ...Option) ([]Key, error) {
	return call[[]Key](ctx, g.c, "GET", "/v1/keys", nil, options)
}

// Revoke an API key. It stops working at once.
func (g KeysAPI) Revoke(ctx context.Context, in KeysRevoke, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "DELETE", "/v1/keys/{id}", in, options)
}

// LabelsAPI has the operations of the group labels.
type LabelsAPI struct{ c *Client }

// Put a label on a chat.
func (g LabelsAPI) Add(ctx context.Context, in LabelsAdd, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "POST", "/v1/devices/{device}/labels/{label}/chats/{chat}", in, options)
}

// Put a label on one message.
func (g LabelsAPI) AddMessage(ctx context.Context, in LabelsAddMessage, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "POST", "/v1/devices/{device}/labels/{label}/messages/{id}", in, options)
}

// Delete a label.
func (g LabelsAPI) Delete(ctx context.Context, in LabelsDelete, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "DELETE", "/v1/devices/{device}/labels/{label}", in, options)
}

// List the labels and the chats that carry them.
func (g LabelsAPI) List(ctx context.Context, in LabelsList, options ...Option) ([]Label, error) {
	return call[[]Label](ctx, g.c, "GET", "/v1/devices/{device}/labels", in, options)
}

// Create a label, or change the one with this id.
func (g LabelsAPI) Save(ctx context.Context, in LabelsSave, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "PUT", "/v1/devices/{device}/labels/{label}", in, options)
}

// Take a label off a chat.
func (g LabelsAPI) Take(ctx context.Context, in LabelsTake, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "DELETE", "/v1/devices/{device}/labels/{label}/chats/{chat}", in, options)
}

// Take a label off one message.
func (g LabelsAPI) TakeMessage(ctx context.Context, in LabelsTakeMessage, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "DELETE", "/v1/devices/{device}/labels/{label}/messages/{id}", in, options)
}

// MediaAPI has the operations of the group media.
type MediaAPI struct{ c *Client }

// Make a file fit for WhatsApp without sending it, such as any sound into a voice message. `server.info` says whether sound and video work here.
func (g MediaAPI) Convert(ctx context.Context, in MediaConvert, options ...Option) (Ready, error) {
	return call[Ready](ctx, g.c, "POST", "/v1/media/convert", in, options)
}

// Delete a stored file for good. The messages that hold it stay, without it.
func (g MediaAPI) Delete(ctx context.Context, in MediaDelete, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "DELETE", "/v1/media/{id}", in, options)
}

// Download a stored file.
func (g MediaAPI) Get(ctx context.Context, in MediaGet, options ...Option) (*http.Response, error) {
	return open(ctx, g.c, "GET", "/v1/media/{id}", in, options)
}

// Store a file once and use its id in later requests.
func (g MediaAPI) Upload(ctx context.Context, in MediaUpload, options ...Option) (Stored, error) {
	return call[Stored](ctx, g.c, "POST", "/v1/media", in, options)
}

// MessagesAPI has the operations of the group messages.
type MessagesAPI struct{ c *Client }

// Answer an invitation to an event.
func (g MessagesAPI) AnswerEvent(ctx context.Context, in MessagesAnswerEvent, options ...Option) (Sent, error) {
	return call[Sent](ctx, g.c, "PUT", "/v1/devices/{device}/messages/{id}/answer", in, options)
}

// Say no to a request for money, or take back your own.
func (g MessagesAPI) AnswerPayment(ctx context.Context, in MessagesAnswerPayment, options ...Option) (Sent, error) {
	return call[Sent](ctx, g.c, "POST", "/v1/devices/{device}/messages/{id}/payment-answer", in, options)
}

// Send a message that waits for a person.
func (g MessagesAPI) Approve(ctx context.Context, in MessagesApprove, options ...Option) (Message, error) {
	return call[Message](ctx, g.c, "POST", "/v1/devices/{device}/messages/{id}/approve", in, options)
}

// Ask your phone for a message that could not be read here. Its words take the place of the empty one when they come.
func (g MessagesAPI) AskAgain(ctx context.Context, in MessagesAskAgain, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "POST", "/v1/devices/{device}/messages/{id}/ask-again", in, options)
}

// Call off an event or a planned call that this number sent. Everybody in the chat sees it.
func (g MessagesAPI) CallOff(ctx context.Context, in MessagesCallOff, options ...Option) (Sent, error) {
	return call[Sent](ctx, g.c, "POST", "/v1/devices/{device}/messages/{id}/call-off", in, options)
}

// Take back a message that is still waiting to be sent.
func (g MessagesAPI) Cancel(ctx context.Context, in MessagesCancel, options ...Option) (Message, error) {
	return call[Message](ctx, g.c, "POST", "/v1/devices/{device}/messages/{id}/cancel", in, options)
}

// Comment on a post in the announcement group of a community.
func (g MessagesAPI) Comment(ctx context.Context, in MessagesComment, options ...Option) (Sent, error) {
	return call[Sent](ctx, g.c, "POST", "/v1/devices/{device}/messages/{id}/comments", in, options)
}

// Delete a message on the devices of this number only.
func (g MessagesAPI) DeleteForMe(ctx context.Context, in MessagesDeleteForMe, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "POST", "/v1/devices/{device}/messages/{id}/delete-for-me", in, options)
}

// Change the text of a sent message. WhatsApp allows this for 15 minutes, and for 30 days in a channel.
func (g MessagesAPI) Edit(ctx context.Context, in MessagesEdit, options ...Option) (Sent, error) {
	return call[Sent](ctx, g.c, "PUT", "/v1/devices/{device}/messages/{id}", in, options)
}

// List or search the messages of all your devices at once, newest first.
func (g MessagesAPI) Everywhere(ctx context.Context, in MessagesEverywhere, options ...Option) (Found, error) {
	return call[Found](ctx, g.c, "GET", "/v1/messages", in, options)
}

// Download the file of a message.
func (g MessagesAPI) File(ctx context.Context, in MessagesFile, options ...Option) (*http.Response, error) {
	return open(ctx, g.c, "GET", "/v1/devices/{device}/messages/{id}/file", in, options)
}

// Make a link to the file of a message that works for a while without a key.
func (g MessagesAPI) FileLink(ctx context.Context, in MessagesFileLink, options ...Option) (FileLink, error) {
	return call[FileLink](ctx, g.c, "POST", "/v1/devices/{device}/messages/{id}/file-link", in, options)
}

// Forward a message with its files to another chat.
func (g MessagesAPI) Forward(ctx context.Context, in MessagesForward, options ...Option) (Message, error) {
	return call[Message](ctx, g.c, "POST", "/v1/devices/{device}/messages/{id}/forward", in, options)
}

// Read one message and how far it got.
func (g MessagesAPI) Get(ctx context.Context, in MessagesGet, options ...Option) (Message, error) {
	return call[Message](ctx, g.c, "GET", "/v1/devices/{device}/messages/{id}", in, options)
}

// List messages, newest first, of one chat or of all, with filters and search.
func (g MessagesAPI) List(ctx context.Context, in MessagesList, options ...Option) (Found, error) {
	return call[Found](ctx, g.c, "GET", "/v1/devices/{device}/messages", in, options)
}

// Make a message id before you send. Give it as `id` to a send operation, and your own records know the message first.
func (g MessagesAPI) NewID(ctx context.Context, in MessagesNewID, options ...Option) (NewId, error) {
	return call[NewId](ctx, g.c, "GET", "/v1/devices/{device}/new-message-id", in, options)
}

// Read what somebody ordered with a message: each product with its price, and the sum.
func (g MessagesAPI) Order(ctx context.Context, in MessagesOrder, options ...Option) (Order, error) {
	return call[Order](ctx, g.c, "GET", "/v1/devices/{device}/messages/{id}/order", in, options)
}

// Pin a message in its chat for everyone.
func (g MessagesAPI) Pin(ctx context.Context, in MessagesPin, options ...Option) (Sent, error) {
	return call[Sent](ctx, g.c, "POST", "/v1/devices/{device}/messages/{id}/pin", in, options)
}

// Plan a call that people can say yes to. `messages.call_off` takes it back.
func (g MessagesAPI) PlanCall(ctx context.Context, in MessagesPlanCall, options ...Option) (Message, error) {
	return call[Message](ctx, g.c, "POST", "/v1/devices/{device}/messages/scheduled-call", in, options)
}

// Tell the sender that a voice note was played.
func (g MessagesAPI) Played(ctx context.Context, in MessagesPlayed, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "POST", "/v1/devices/{device}/messages/{id}/played", in, options)
}

// Write to a practice number as one of its people, to try your webhook or bot without a phone. Real numbers refuse it.
func (g MessagesAPI) Practice(ctx context.Context, in MessagesPractice, options ...Option) (RelayTaken, error) {
	return call[RelayTaken](ctx, g.c, "POST", "/v1/devices/{device}/messages/practice", in, options)
}

// Press a button or choose a row in a message that came in, as a person would.
func (g MessagesAPI) Press(ctx context.Context, in MessagesPress, options ...Option) (Message, error) {
	return call[Message](ctx, g.c, "POST", "/v1/devices/{device}/messages/{id}/press", in, options)
}

// Read a message in WhatsApp's own form, with everything in it that no other field shows.
func (g MessagesAPI) Raw(ctx context.Context, in MessagesRaw, options ...Option) (Whole, error) {
	return call[Whole](ctx, g.c, "GET", "/v1/devices/{device}/messages/{id}/raw", in, options)
}

// React to a message with an emoji.
func (g MessagesAPI) React(ctx context.Context, in MessagesReact, options ...Option) (Sent, error) {
	return call[Sent](ctx, g.c, "PUT", "/v1/devices/{device}/messages/{id}/reaction", in, options)
}

// List who reacted to a message and with what.
func (g MessagesAPI) Reactions(ctx context.Context, in MessagesReactions, options ...Option) ([]Reaction, error) {
	return call[[]Reaction](ctx, g.c, "GET", "/v1/devices/{device}/messages/{id}/reactions", in, options)
}

// Send the read receipt of a received message.
func (g MessagesAPI) Read(ctx context.Context, in MessagesRead, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "POST", "/v1/devices/{device}/messages/{id}/read", in, options)
}

// List who got, read and played a sent message, with the times. For a status these are its viewers.
func (g MessagesAPI) Receipts(ctx context.Context, in MessagesReceipts, options ...Option) (Readers, error) {
	return call[Readers](ctx, g.c, "GET", "/v1/devices/{device}/messages/{id}/receipts", in, options)
}

// End a message that waits for a person, so that it is never sent.
func (g MessagesAPI) Refuse(ctx context.Context, in MessagesRefuse, options ...Option) (Message, error) {
	return call[Message](ctx, g.c, "POST", "/v1/devices/{device}/messages/{id}/refuse", in, options)
}

// Report one message or status to WhatsApp. `groups.report` tells the admins of a group instead.
func (g MessagesAPI) Report(ctx context.Context, in MessagesReport, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "POST", "/v1/devices/{device}/messages/{id}/report", in, options)
}

// Ask where somebody is, with a button that sends their location.
func (g MessagesAPI) RequestLocation(ctx context.Context, in MessagesRequestLocation, options ...Option) (Message, error) {
	return call[Message](ctx, g.c, "POST", "/v1/devices/{device}/messages/location-request", in, options)
}

// Ask for money with WhatsApp's own payment request, in countries where WhatsApp can pay.
func (g MessagesAPI) RequestPayment(ctx context.Context, in MessagesRequestPayment, options ...Option) (Message, error) {
	return call[Message](ctx, g.c, "POST", "/v1/devices/{device}/messages/payment-request", in, options)
}

// Ask a person who hides their number to share it.
func (g MessagesAPI) RequestPhone(ctx context.Context, in MessagesRequestPhone, options ...Option) (Message, error) {
	return call[Message](ctx, g.c, "POST", "/v1/devices/{device}/messages/phone-request", in, options)
}

// Delete a message for everyone. Group admins can delete messages of others.
func (g MessagesAPI) Revoke(ctx context.Context, in MessagesRevoke, options ...Option) (Sent, error) {
	return call[Sent](ctx, g.c, "DELETE", "/v1/devices/{device}/messages/{id}", in, options)
}

// Find messages by their words, in one chat or in all.
func (g MessagesAPI) Search(ctx context.Context, in MessagesSearch, options ...Option) (Hits, error) {
	return call[Hits](ctx, g.c, "GET", "/v1/devices/{device}/messages/search", in, options)
}

// Send a message of any kind. `type` says which one.
func (g MessagesAPI) Send(ctx context.Context, in MessagesSend, options ...Option) (Message, error) {
	return call[Message](ctx, g.c, "POST", "/v1/devices/{device}/messages", in, options)
}

// Send several images and videos as one album.
func (g MessagesAPI) SendAlbum(ctx context.Context, in MessagesSendAlbum, options ...Option) (Message, error) {
	return call[Message](ctx, g.c, "POST", "/v1/devices/{device}/messages/album", in, options)
}

// Send an audio file.
func (g MessagesAPI) SendAudio(ctx context.Context, in MessagesSendAudio, options ...Option) (Message, error) {
	return call[Message](ctx, g.c, "POST", "/v1/devices/{device}/messages/audio", in, options)
}

// Send a bill with its products, the total, and how to pay it.
func (g MessagesAPI) SendBill(ctx context.Context, in MessagesSendBill, options ...Option) (Message, error) {
	return call[Message](ctx, g.c, "POST", "/v1/devices/{device}/messages/bill", in, options)
}

// Send a text with buttons, and an image or video above it if you like.
func (g MessagesAPI) SendButtons(ctx context.Context, in MessagesSendButtons, options ...Option) (Message, error) {
	return call[Message](ctx, g.c, "POST", "/v1/devices/{device}/messages/buttons", in, options)
}

// Send cards that people swipe through.
func (g MessagesAPI) SendCarousel(ctx context.Context, in MessagesSendCarousel, options ...Option) (Message, error) {
	return call[Message](ctx, g.c, "POST", "/v1/devices/{device}/messages/carousel", in, options)
}

// Send the whole catalog of a business.
func (g MessagesAPI) SendCatalog(ctx context.Context, in MessagesSendCatalog, options ...Option) (Message, error) {
	return call[Message](ctx, g.c, "POST", "/v1/devices/{device}/messages/catalog", in, options)
}

// Send somebody the invitation to run a channel with you, made by `channels.invite_admin`.
func (g MessagesAPI) SendChannelAdminInvite(ctx context.Context, in MessagesSendChannelAdminInvite, options ...Option) (Message, error) {
	return call[Message](ctx, g.c, "POST", "/v1/devices/{device}/messages/channel-admin-invite", in, options)
}

// Send a card that invites people to follow a channel.
func (g MessagesAPI) SendChannelInvite(ctx context.Context, in MessagesSendChannelInvite, options ...Option) (Message, error) {
	return call[Message](ctx, g.c, "POST", "/v1/devices/{device}/messages/channel-invite", in, options)
}

// Send one or more contacts.
func (g MessagesAPI) SendContacts(ctx context.Context, in MessagesSendContacts, options ...Option) (Message, error) {
	return call[Message](ctx, g.c, "POST", "/v1/devices/{device}/messages/contacts", in, options)
}

// Send any file as a document.
func (g MessagesAPI) SendDocument(ctx context.Context, in MessagesSendDocument, options ...Option) (Message, error) {
	return call[Message](ctx, g.c, "POST", "/v1/devices/{device}/messages/document", in, options)
}

// Send an event that people can answer.
func (g MessagesAPI) SendEvent(ctx context.Context, in MessagesSendEvent, options ...Option) (Message, error) {
	return call[Message](ctx, g.c, "POST", "/v1/devices/{device}/messages/event", in, options)
}

// Send a form of several screens (a WhatsApp Flow) with a button that opens it. Only a number on the official API can.
func (g MessagesAPI) SendFlow(ctx context.Context, in MessagesSendFlow, options ...Option) (Message, error) {
	return call[Message](ctx, g.c, "POST", "/v1/devices/{device}/messages/flow", in, options)
}

// Send a short clip that plays in a loop without sound. GIF files are converted.
func (g MessagesAPI) SendGif(ctx context.Context, in MessagesSendGif, options ...Option) (Message, error) {
	return call[Message](ctx, g.c, "POST", "/v1/devices/{device}/messages/gif", in, options)
}

// Send a private invitation to a group.
func (g MessagesAPI) SendGroupInvite(ctx context.Context, in MessagesSendGroupInvite, options ...Option) (Message, error) {
	return call[Message](ctx, g.c, "POST", "/v1/devices/{device}/messages/group-invite", in, options)
}

// Send an image.
func (g MessagesAPI) SendImage(ctx context.Context, in MessagesSendImage, options ...Option) (Message, error) {
	return call[Message](ctx, g.c, "POST", "/v1/devices/{device}/messages/image", in, options)
}

// Send an invoice: an image or a PDF with a note, which phones show as a payment.
func (g MessagesAPI) SendInvoice(ctx context.Context, in MessagesSendInvoice, options ...Option) (Message, error) {
	return call[Message](ctx, g.c, "POST", "/v1/devices/{device}/messages/invoice", in, options)
}

// Send a link with a preview. What you leave out is read from the page.
func (g MessagesAPI) SendLink(ctx context.Context, in MessagesSendLink, options ...Option) (Message, error) {
	return call[Message](ctx, g.c, "POST", "/v1/devices/{device}/messages/link", in, options)
}

// Send a list that opens with a button.
func (g MessagesAPI) SendList(ctx context.Context, in MessagesSendList, options ...Option) (Message, error) {
	return call[Message](ctx, g.c, "POST", "/v1/devices/{device}/messages/list", in, options)
}

// Send a live location.
func (g MessagesAPI) SendLiveLocation(ctx context.Context, in MessagesSendLiveLocation, options ...Option) (Message, error) {
	return call[Message](ctx, g.c, "POST", "/v1/devices/{device}/messages/live-location", in, options)
}

// Send a place on the map.
func (g MessagesAPI) SendLocation(ctx context.Context, in MessagesSendLocation, options ...Option) (Message, error) {
	return call[Message](ctx, g.c, "POST", "/v1/devices/{device}/messages/location", in, options)
}

// Send an order that was put together in a catalog. `business.order` reads its products with `order` and `token`.
func (g MessagesAPI) SendOrder(ctx context.Context, in MessagesSendOrder, options ...Option) (Message, error) {
	return call[Message](ctx, g.c, "POST", "/v1/devices/{device}/messages/order", in, options)
}

// Tell how far an order is that you sent a bill for.
func (g MessagesAPI) SendOrderStatus(ctx context.Context, in MessagesSendOrderStatus, options ...Option) (Message, error) {
	return call[Message](ctx, g.c, "POST", "/v1/devices/{device}/messages/order-status", in, options)
}

// Send a poll.
func (g MessagesAPI) SendPoll(ctx context.Context, in MessagesSendPoll, options ...Option) (Message, error) {
	return call[Message](ctx, g.c, "POST", "/v1/devices/{device}/messages/poll", in, options)
}

// Send a product of a WhatsApp catalog.
func (g MessagesAPI) SendProduct(ctx context.Context, in MessagesSendProduct, options ...Option) (Message, error) {
	return call[Message](ctx, g.c, "POST", "/v1/devices/{device}/messages/product", in, options)
}

// Send several products of a WhatsApp catalog in one message.
func (g MessagesAPI) SendProducts(ctx context.Context, in MessagesSendProducts, options ...Option) (Message, error) {
	return call[Message](ctx, g.c, "POST", "/v1/devices/{device}/messages/products", in, options)
}

// Send a quiz: a poll with one right answer.
func (g MessagesAPI) SendQuiz(ctx context.Context, in MessagesSendQuiz, options ...Option) (Message, error) {
	return call[Message](ctx, g.c, "POST", "/v1/devices/{device}/messages/quiz", in, options)
}

// Send anything WhatsApp can carry, written in the form of WhatsApp's own protocol. `messages.raw` shows the form of a message you have.
func (g MessagesAPI) SendRaw(ctx context.Context, in MessagesSendRaw, options ...Option) (Message, error) {
	return call[Message](ctx, g.c, "POST", "/v1/devices/{device}/messages/raw", in, options)
}

// Send a sticker. Images, GIFs and short videos are converted.
func (g MessagesAPI) SendSticker(ctx context.Context, in MessagesSendSticker, options ...Option) (Message, error) {
	return call[Message](ctx, g.c, "POST", "/v1/devices/{device}/messages/sticker", in, options)
}

// Send a template that Meta approved, the only way to write first with a number on the official API. `cloud.templates` lists them.
func (g MessagesAPI) SendTemplate(ctx context.Context, in MessagesSendTemplate, options ...Option) (Message, error) {
	return call[Message](ctx, g.c, "POST", "/v1/devices/{device}/messages/template", in, options)
}

// Send a text message to a person, group or channel.
func (g MessagesAPI) SendText(ctx context.Context, in MessagesSendText, options ...Option) (Message, error) {
	return call[Message](ctx, g.c, "POST", "/v1/devices/{device}/messages/text", in, options)
}

// Send a video.
func (g MessagesAPI) SendVideo(ctx context.Context, in MessagesSendVideo, options ...Option) (Message, error) {
	return call[Message](ctx, g.c, "POST", "/v1/devices/{device}/messages/video", in, options)
}

// Send a round video note.
func (g MessagesAPI) SendVideoNote(ctx context.Context, in MessagesSendVideoNote, options ...Option) (Message, error) {
	return call[Message](ctx, g.c, "POST", "/v1/devices/{device}/messages/video-note", in, options)
}

// Send a voice note. Any audio file is converted.
func (g MessagesAPI) SendVoice(ctx context.Context, in MessagesSendVoice, options ...Option) (Message, error) {
	return call[Message](ctx, g.c, "POST", "/v1/devices/{device}/messages/voice", in, options)
}

// Star a message.
func (g MessagesAPI) Star(ctx context.Context, in MessagesStar, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "POST", "/v1/devices/{device}/messages/{id}/star", in, options)
}

// Read every step of a message with its time, what your webhooks were told, and what you can do now.
func (g MessagesAPI) Story(ctx context.Context, in MessagesStory, options ...Option) (Story, error) {
	return call[Story](ctx, g.c, "GET", "/v1/devices/{device}/messages/{id}/story", in, options)
}

// Unpin a message.
func (g MessagesAPI) Unpin(ctx context.Context, in MessagesUnpin, options ...Option) (Sent, error) {
	return call[Sent](ctx, g.c, "DELETE", "/v1/devices/{device}/messages/{id}/pin", in, options)
}

// Take a reaction back.
func (g MessagesAPI) Unreact(ctx context.Context, in MessagesUnreact, options ...Option) (Sent, error) {
	return call[Sent](ctx, g.c, "DELETE", "/v1/devices/{device}/messages/{id}/reaction", in, options)
}

// Remove the star from a message.
func (g MessagesAPI) Unstar(ctx context.Context, in MessagesUnstar, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "DELETE", "/v1/devices/{device}/messages/{id}/star", in, options)
}

// Vote in a poll or a quiz. The options replace an earlier vote.
func (g MessagesAPI) Vote(ctx context.Context, in MessagesVote, options ...Option) (Sent, error) {
	return call[Sent](ctx, g.c, "PUT", "/v1/devices/{device}/messages/{id}/vote", in, options)
}

// Count the votes of a poll or quiz, or the answers to an event.
func (g MessagesAPI) Votes(ctx context.Context, in MessagesVotes, options ...Option) ([]Tally, error) {
	return call[[]Tally](ctx, g.c, "GET", "/v1/devices/{device}/messages/{id}/votes", in, options)
}

// List the messages that wait until a person approves them, the oldest first.
func (g MessagesAPI) Waiting(ctx context.Context, options ...Option) ([]Waiting, error) {
	return call[[]Waiting](ctx, g.c, "GET", "/v1/approvals", nil, options)
}

// Write down what somebody says in a voice message or a video. The words stay with the message, as `transcript` in its metadata.
func (g MessagesAPI) Words(ctx context.Context, in MessagesWords, options ...Option) (Words, error) {
	return call[Words](ctx, g.c, "POST", "/v1/devices/{device}/messages/{id}/words", in, options)
}

// OptOutsAPI has the operations of the group opt_outs.
type OptOutsAPI struct{ c *Client }

// Leave a person out of every blast.
func (g OptOutsAPI) Add(ctx context.Context, in OptOutsAdd, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "PUT", "/v1/devices/{device}/opt-outs/{contact}", in, options)
}

// List the people who get no blasts.
func (g OptOutsAPI) List(ctx context.Context, in OptOutsList, options ...Option) ([]OptOut, error) {
	return call[[]OptOut](ctx, g.c, "GET", "/v1/devices/{device}/opt-outs", in, options)
}

// Let a person get blasts again. Only do this when they agreed.
func (g OptOutsAPI) Remove(ctx context.Context, in OptOutsRemove, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "DELETE", "/v1/devices/{device}/opt-outs/{contact}", in, options)
}

// PluginsAPI has the operations of the group plugins.
type PluginsAPI struct{ c *Client }

// List the plugins that come with WavePost, with the settings each one has.
func (g PluginsAPI) Catalog(ctx context.Context, options ...Option) ([]PluginHead, error) {
	return call[[]PluginHead](ctx, g.c, "GET", "/v1/plugins/catalog", nil, options)
}

// Remove a plugin with everything it kept.
func (g PluginsAPI) Delete(ctx context.Context, in PluginsDelete, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "DELETE", "/v1/plugins/{id}", in, options)
}

// Read one plugin with its source.
func (g PluginsAPI) Get(ctx context.Context, in PluginsGet, options ...Option) (WithSource, error) {
	return call[WithSource](ctx, g.c, "GET", "/v1/plugins/{id}", in, options)
}

// Install a plugin from the catalog or from its source. An id that is there already gets the new source and keeps its settings.
func (g PluginsAPI) Install(ctx context.Context, in PluginsInstall, options ...Option) (Plugin, error) {
	return call[Plugin](ctx, g.c, "POST", "/v1/plugins", in, options)
}

// List the plugins, and how each one does.
func (g PluginsAPI) List(ctx context.Context, options ...Option) ([]Plugin, error) {
	return call[[]Plugin](ctx, g.c, "GET", "/v1/plugins", nil, options)
}

// Read the last lines a plugin wrote, and how many events it missed.
func (g PluginsAPI) Log(ctx context.Context, in PluginsLog, options ...Option) (PluginLog, error) {
	return call[PluginLog](ctx, g.c, "GET", "/v1/plugins/{id}/log", in, options)
}

// Change the settings, the permissions or the device of a plugin, pause it, or let it go on.
func (g PluginsAPI) Update(ctx context.Context, in PluginsUpdate, options ...Option) (Plugin, error) {
	return call[Plugin](ctx, g.c, "PATCH", "/v1/plugins/{id}", in, options)
}

// PrivacyAPI has the operations of the group privacy.
type PrivacyAPI struct{ c *Client }

// Change who can see or do one thing.
func (g PrivacyAPI) Change(ctx context.Context, in PrivacyChange, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "PUT", "/v1/devices/{device}/privacy/{setting}", in, options)
}

// Read who can see what of this number.
func (g PrivacyAPI) Get(ctx context.Context, in PrivacyGet, options ...Option) (Privacy, error) {
	return call[Privacy](ctx, g.c, "GET", "/v1/devices/{device}/privacy", in, options)
}

// Choose whether the phone and all linked devices of this number make previews of links.
func (g PrivacyAPI) LinkPreviews(ctx context.Context, in PrivacyLinkPreviews2, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "PUT", "/v1/devices/{device}/privacy/link-previews", in, options)
}

// Set the timer that new chats begin with. 0 lets messages stay.
func (g PrivacyAPI) NewChatsDisappear(ctx context.Context, in PrivacyNewChatsDisappear, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "PUT", "/v1/devices/{device}/privacy/new-chats-disappear", in, options)
}

// ProfileAPI has the operations of the group profile.
type ProfileAPI struct{ c *Client }

// List the phone and the programs that are linked to this number. WhatsApp tells their numbers, not their names.
func (g ProfileAPI) Devices(ctx context.Context, in ProfileDevices, options ...Option) ([]LinkedDevice, error) {
	return call[[]LinkedDevice](ctx, g.c, "GET", "/v1/devices/{device}/profile/devices", in, options)
}

// Show this number as online or offline. While it is online, its phone stays silent for new messages.
func (g ProfileAPI) Presence(ctx context.Context, in ProfilePresence2, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "PUT", "/v1/devices/{device}/profile/presence", in, options)
}

// Remove the short text status.
func (g ProfileAPI) RemoveNote(ctx context.Context, in ProfileRemoveNote, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "DELETE", "/v1/devices/{device}/profile/note", in, options)
}

// Remove the profile picture.
func (g ProfileAPI) RemovePicture(ctx context.Context, in ProfileRemovePicture, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "DELETE", "/v1/devices/{device}/profile/picture", in, options)
}

// Change the about text.
func (g ProfileAPI) SetAbout(ctx context.Context, in ProfileSetAbout2, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "PUT", "/v1/devices/{device}/profile/about", in, options)
}

// Change the name other people see.
func (g ProfileAPI) SetName(ctx context.Context, in ProfileSetName2, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "PUT", "/v1/devices/{device}/profile/name", in, options)
}

// Set a short text status with an emoji that can end by itself.
func (g ProfileAPI) SetNote(ctx context.Context, in ProfileSetNote2, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "PUT", "/v1/devices/{device}/profile/note", in, options)
}

// Change the profile picture.
func (g ProfileAPI) SetPicture(ctx context.Context, in ProfileSetPicture2, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "PUT", "/v1/devices/{device}/profile/picture", in, options)
}

// ProxiesAPI has the operations of the group proxies.
type ProxiesAPI struct{ c *Client }

// Add a proxy to the shared list. Some numbers move to it, and all others keep theirs.
func (g ProxiesAPI) Add(ctx context.Context, in ProxiesAdd, options ...Option) (Listed, error) {
	return call[Listed](ctx, g.c, "POST", "/v1/proxies", in, options)
}

// Give a proxy of the shared list another address.
func (g ProxiesAPI) Change(ctx context.Context, in ProxiesChange, options ...Option) (Listed, error) {
	return call[Listed](ctx, g.c, "PUT", "/v1/proxies/{proxy}", in, options)
}

// List the proxies your numbers share, and which number goes through which.
func (g ProxiesAPI) List(ctx context.Context, options ...Option) ([]Listed, error) {
	return call[[]Listed](ctx, g.c, "GET", "/v1/proxies", nil, options)
}

// Take a proxy off the shared list. Its numbers move to the others.
func (g ProxiesAPI) Remove(ctx context.Context, in ProxiesRemove, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "DELETE", "/v1/proxies/{proxy}", in, options)
}

// Try a proxy: whether WhatsApp can be reached through it, from which address it leaves, and in which country.
func (g ProxiesAPI) Test(ctx context.Context, in ProxiesTest, options ...Option) (ProxyTried, error) {
	return call[ProxyTried](ctx, g.c, "POST", "/v1/proxies/{proxy}/test", in, options)
}

// QuickRepliesAPI has the operations of the group quick_replies.
type QuickRepliesAPI struct{ c *Client }

// Delete a quick reply.
func (g QuickRepliesAPI) Delete(ctx context.Context, in QuickRepliesDelete, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "DELETE", "/v1/devices/{device}/quick-replies/{id}", in, options)
}

// Save a quick reply that also appears in WhatsApp Business.
func (g QuickRepliesAPI) Save(ctx context.Context, in QuickRepliesSave, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "PUT", "/v1/devices/{device}/quick-replies/{id}", in, options)
}

// RelayAPI has the operations of the group relay.
type RelayAPI struct{ c *Client }

// Hand the messages of a device to a program of yours in place of a linked phone, for a web chat, SMS or any other way to people.
func (g RelayAPI) Connect(ctx context.Context, in RelayConnect, options ...Option) (Relay, error) {
	return call[Relay](ctx, g.c, "PUT", "/v1/devices/{device}/relay", in, options)
}

// Stop handing the messages of a device to a program. Its chats stay, and it can be linked to a phone afterwards.
func (g RelayAPI) Disconnect(ctx context.Context, in RelayDisconnect, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "DELETE", "/v1/devices/{device}/relay", in, options)
}

// Read which program carries the messages of a device.
func (g RelayAPI) Get(ctx context.Context, in RelayGet, options ...Option) (Relay, error) {
	return call[Relay](ctx, g.c, "GET", "/v1/devices/{device}/relay", in, options)
}

// Your program hands in a message that somebody wrote. Webhooks, bots and Chatwoot get it like one from WhatsApp.
func (g RelayAPI) Receive(ctx context.Context, in RelayReceive, options ...Option) (RelayTaken, error) {
	return call[RelayTaken](ctx, g.c, "POST", "/v1/devices/{device}/relay/messages", in, options)
}

// Your program tells that messages were delivered, read or played, or that they failed.
func (g RelayAPI) Status(ctx context.Context, in RelayStatus2, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "POST", "/v1/devices/{device}/relay/status", in, options)
}

// RulesAPI has the operations of the group rules.
type RulesAPI struct{ c *Client }

// Answer, react, label or forward by itself when a message fits.
func (g RulesAPI) Create(ctx context.Context, in RulesCreate, options ...Option) (Rule, error) {
	return call[Rule](ctx, g.c, "POST", "/v1/devices/{device}/rules", in, options)
}

// Remove a rule.
func (g RulesAPI) Delete(ctx context.Context, in RulesDelete, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "DELETE", "/v1/devices/{device}/rules/{id}", in, options)
}

// Read one rule.
func (g RulesAPI) Get(ctx context.Context, in RulesGet, options ...Option) (Rule, error) {
	return call[Rule](ctx, g.c, "GET", "/v1/devices/{device}/rules/{id}", in, options)
}

// List the automatic answers of a device.
func (g RulesAPI) List(ctx context.Context, in RulesList, options ...Option) ([]Rule, error) {
	return call[[]Rule](ctx, g.c, "GET", "/v1/devices/{device}/rules", in, options)
}

// See which automatic answer a text would get, and why the others stay quiet. Nothing goes to WhatsApp.
func (g RulesAPI) Test(ctx context.Context, in RulesTest, options ...Option) ([]Tried, error) {
	return call[[]Tried](ctx, g.c, "POST", "/v1/devices/{device}/rules/test", in, options)
}

// Change a rule. Only the fields you send change.
func (g RulesAPI) Update(ctx context.Context, in RulesUpdate, options ...Option) (Rule, error) {
	return call[Rule](ctx, g.c, "PATCH", "/v1/devices/{device}/rules/{id}", in, options)
}

// SchedulesAPI has the operations of the group schedules.
type SchedulesAPI struct{ c *Client }

// End a schedule for good.
func (g SchedulesAPI) Cancel(ctx context.Context, in SchedulesCancel, options ...Option) (Schedule, error) {
	return call[Schedule](ctx, g.c, "POST", "/v1/devices/{device}/schedules/{id}/cancel", in, options)
}

// Send a message later, or let a bot begin, once or every hour, day, week or month.
func (g SchedulesAPI) Create(ctx context.Context, in SchedulesCreate, options ...Option) (Schedule, error) {
	return call[Schedule](ctx, g.c, "POST", "/v1/devices/{device}/schedules", in, options)
}

// Read one schedule.
func (g SchedulesAPI) Get(ctx context.Context, in SchedulesGet, options ...Option) (Schedule, error) {
	return call[Schedule](ctx, g.c, "GET", "/v1/devices/{device}/schedules/{id}", in, options)
}

// List the messages planned for later, the next one first.
func (g SchedulesAPI) List(ctx context.Context, in SchedulesList, options ...Option) ([]Schedule, error) {
	return call[[]Schedule](ctx, g.c, "GET", "/v1/devices/{device}/schedules", in, options)
}

// Pause a schedule.
func (g SchedulesAPI) Pause(ctx context.Context, in SchedulesPause, options ...Option) (Schedule, error) {
	return call[Schedule](ctx, g.c, "POST", "/v1/devices/{device}/schedules/{id}/pause", in, options)
}

// Continue a paused schedule. What it missed is not sent afterwards.
func (g SchedulesAPI) Resume(ctx context.Context, in SchedulesResume, options ...Option) (Schedule, error) {
	return call[Schedule](ctx, g.c, "POST", "/v1/devices/{device}/schedules/{id}/resume", in, options)
}

// ServerAPI has the operations of the group server.
type ServerAPI struct{ c *Client }

// Read who did what in the last 90 days: each request that changed something, its key, its address and how it ended.
func (g ServerAPI) Audit(ctx context.Context, in ServerAudit, options ...Option) (Page, error) {
	return call[Page](ctx, g.c, "GET", "/v1/server/audit", in, options)
}

// Change settings of the server. They are checked, kept in `settings.env` in its data folder, and count from its next start on. The answer shows every setting as it will be.
func (g ServerAPI) ChangeSettings(ctx context.Context, in ServerChangeSettings, options ...Option) ([]Active, error) {
	return call[[]Active](ctx, g.c, "PATCH", "/v1/server/settings", in, options)
}

// Read how the server is doing, in words: the disk, memory, faults, the bucket, the live copy and its version, and what to do about each.
func (g ServerAPI) Health(ctx context.Context, options ...Option) (Condition, error) {
	return call[Condition](ctx, g.c, "GET", "/v1/server/health", nil, options)
}

// Read the version and the limits of this server, and whether a newer version is out.
func (g ServerAPI) Info(ctx context.Context, options ...Option) (ServerInfo, error) {
	return call[ServerInfo](ctx, g.c, "GET", "/v1/server", nil, options)
}

// Read the last 300 warnings and errors of this server, newest first. They are kept until it ends.
func (g ServerAPI) Log(ctx context.Context, options ...Option) ([]Line, error) {
	return call[[]Line](ctx, g.c, "GET", "/v1/server/log", nil, options)
}

// Read what the server handled since its start, and the memory and disk it uses.
func (g ServerAPI) Metrics(ctx context.Context, options ...Option) (Metrics, error) {
	return call[Metrics](ctx, g.c, "GET", "/v1/server/metrics", nil, options)
}

// End the program in order and start it again at once. Numbers are back within seconds, and nothing that waits is lost.
func (g ServerAPI) Restart(ctx context.Context, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "POST", "/v1/server/restart", nil, options)
}

// Read which settings the server was started with. A secret is only named.
func (g ServerAPI) Settings(ctx context.Context, options ...Option) ([]Active, error) {
	return call[[]Active](ctx, g.c, "GET", "/v1/server/settings", nil, options)
}

// Count the messages of all your devices: by day or hour, by kind, by hour of the day, and the busiest chats.
func (g ServerAPI) Stats(ctx context.Context, in ServerStats, options ...Option) (Stats, error) {
	return call[Stats](ctx, g.c, "GET", "/v1/server/stats", in, options)
}

// Install the newest version and start it. It is fetched from our releases, its signature is checked, and it first opens a copy of your data. If it does not start, the version before goes on. Takes up to a few minutes, and numbers are away for seconds.
func (g ServerAPI) Update(ctx context.Context, options ...Option) (Release, error) {
	return call[Release](ctx, g.c, "POST", "/v1/server/update", nil, options)
}

// SpeechAPI has the operations of the group speech.
type SpeechAPI struct{ c *Client }

// Speak a text into a file, to send as a voice message or to play in a call. It needs a speech server in the settings.
func (g SpeechAPI) Say(ctx context.Context, in SpeechSay, options ...Option) (Ready, error) {
	return call[Ready](ctx, g.c, "POST", "/v1/speech", in, options)
}

// List the voices of the speech server.
func (g SpeechAPI) Voices(ctx context.Context, options ...Option) ([]Voice, error) {
	return call[[]Voice](ctx, g.c, "GET", "/v1/speech/voices", nil, options)
}

// StatusAPI has the operations of the group status.
type StatusAPI struct{ c *Client }

// Delete a status update for everyone who can see it.
func (g StatusAPI) Delete(ctx context.Context, in StatusDelete, options ...Option) (Sent, error) {
	return call[Sent](ctx, g.c, "DELETE", "/v1/devices/{device}/status/{id}", in, options)
}

// List the status updates of the last 24 hours, your own and those of contacts, newest first.
func (g StatusAPI) List(ctx context.Context, in StatusList, options ...Option) ([]Message, error) {
	return call[[]Message](ctx, g.c, "GET", "/v1/devices/{device}/status", in, options)
}

// Post an image as a status update.
func (g StatusAPI) PostImage(ctx context.Context, in StatusPostImage, options ...Option) (Message, error) {
	return call[Message](ctx, g.c, "POST", "/v1/devices/{device}/status/image", in, options)
}

// Post a text as a status update.
func (g StatusAPI) PostText(ctx context.Context, in StatusPostText, options ...Option) (Message, error) {
	return call[Message](ctx, g.c, "POST", "/v1/devices/{device}/status/text", in, options)
}

// Post a video as a status update.
func (g StatusAPI) PostVideo(ctx context.Context, in StatusPostVideo, options ...Option) (Message, error) {
	return call[Message](ctx, g.c, "POST", "/v1/devices/{device}/status/video", in, options)
}

// Post a voice note as a status update. Any audio file is converted.
func (g StatusAPI) PostVoice(ctx context.Context, in StatusPostVoice, options ...Option) (Message, error) {
	return call[Message](ctx, g.c, "POST", "/v1/devices/{device}/status/voice", in, options)
}

// Show a status that is out already to more people, for the rest of its 24 hours.
func (g StatusAPI) SendMore(ctx context.Context, in StatusSendMore, options ...Option) (Message, error) {
	return call[Message](ctx, g.c, "POST", "/v1/devices/{device}/status/{id}/audience", in, options)
}

// TemplatesAPI has the operations of the group templates.
type TemplatesAPI struct{ c *Client }

// Delete a template.
func (g TemplatesAPI) Delete(ctx context.Context, in TemplatesDelete, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "DELETE", "/v1/templates/{id}", in, options)
}

// Read one template.
func (g TemplatesAPI) Get(ctx context.Context, in TemplatesGet, options ...Option) (Template, error) {
	return call[Template](ctx, g.c, "GET", "/v1/templates/{id}", in, options)
}

// List the templates.
func (g TemplatesAPI) List(ctx context.Context, options ...Option) ([]Template, error) {
	return call[[]Template](ctx, g.c, "GET", "/v1/templates", nil, options)
}

// Keep a message with places to fill in, such as `Hi {{name}}`.
func (g TemplatesAPI) Save(ctx context.Context, in TemplatesSave, options ...Option) (Template, error) {
	return call[Template](ctx, g.c, "PUT", "/v1/templates/{id}", in, options)
}

// Send a template with its places filled in.
func (g TemplatesAPI) Send(ctx context.Context, in TemplatesSend, options ...Option) (Message, error) {
	return call[Message](ctx, g.c, "POST", "/v1/devices/{device}/templates/{template}/send", in, options)
}

// WebhooksAPI has the operations of the group webhooks.
type WebhooksAPI struct{ c *Client }

// Send events to an address of yours, of one device or of all.
func (g WebhooksAPI) Create(ctx context.Context, in WebhooksCreate, options ...Option) (Webhook, error) {
	return call[Webhook](ctx, g.c, "POST", "/v1/webhooks", in, options)
}

// Remove a webhook.
func (g WebhooksAPI) Delete(ctx context.Context, in WebhooksDelete, options ...Option) (Done, error) {
	return call[Done](ctx, g.c, "DELETE", "/v1/webhooks/{id}", in, options)
}

// List what was sent to a webhook and how the receiver answered, newest first.
func (g WebhooksAPI) Deliveries(ctx context.Context, in WebhooksDeliveries, options ...Option) ([]Delivery, error) {
	return call[[]Delivery](ctx, g.c, "GET", "/v1/webhooks/{id}/deliveries", in, options)
}

// Read one webhook.
func (g WebhooksAPI) Get(ctx context.Context, in WebhooksGet, options ...Option) (Webhook, error) {
	return call[Webhook](ctx, g.c, "GET", "/v1/webhooks/{id}", in, options)
}

// List the webhooks.
func (g WebhooksAPI) List(ctx context.Context, in WebhooksList, options ...Option) ([]Webhook, error) {
	return call[[]Webhook](ctx, g.c, "GET", "/v1/webhooks", in, options)
}

// Send one delivery again.
func (g WebhooksAPI) Resend(ctx context.Context, in WebhooksResend, options ...Option) (Resent, error) {
	return call[Resent](ctx, g.c, "POST", "/v1/deliveries/{id}/resend", in, options)
}

// Send everything again that a webhook did not accept yet, or everything that happened since a moment.
func (g WebhooksAPI) ResendFailed(ctx context.Context, in WebhooksResendFailed, options ...Option) (Resent, error) {
	return call[Resent](ctx, g.c, "POST", "/v1/webhooks/{id}/resend", in, options)
}

// Make the script for a Google Sheet, with a new key in it. The key is the secret of its webhook.
func (g WebhooksAPI) SheetScript(ctx context.Context, options ...Option) (SheetScript, error) {
	return call[SheetScript](ctx, g.c, "POST", "/v1/webhooks/google-sheets-script", nil, options)
}

// Send a sample event now and read what the receiver answered.
func (g WebhooksAPI) Test(ctx context.Context, in WebhooksTest, options ...Option) (Tested, error) {
	return call[Tested](ctx, g.c, "POST", "/v1/webhooks/{id}/test", in, options)
}

// Change a webhook. Only the fields you send change. A new url clears the secret and headers unless you send them too.
func (g WebhooksAPI) Update(ctx context.Context, in WebhooksUpdate, options ...Option) (Webhook, error) {
	return call[Webhook](ctx, g.c, "PATCH", "/v1/webhooks/{id}", in, options)
}

// WhatsappAPI has the operations of the group whatsapp.
type WhatsappAPI struct{ c *Client }

// List the AI bots that WhatsApp itself offers.
func (g WhatsappAPI) Bots(ctx context.Context, in WhatsappBots, options ...Option) ([]WhatsAppBot, error) {
	return call[[]WhatsAppBot](ctx, g.c, "GET", "/v1/devices/{device}/whatsapp/bots", in, options)
}

// Send a piece of WhatsApp's own protocol. For an `iq` the answer comes back.
func (g WhatsappAPI) Node(ctx context.Context, in WhatsappNode, options ...Option) (NodeAnswer, error) {
	return call[NodeAnswer](ctx, g.c, "POST", "/v1/devices/{device}/whatsapp/node", in, options)
}

// Ask WhatsApp a question by the number of its document, or change something with it.
func (g WhatsappAPI) Query(ctx context.Context, in WhatsappQuery, options ...Option) (any, error) {
	return call[any](ctx, g.c, "POST", "/v1/devices/{device}/whatsapp/query", in, options)
}
