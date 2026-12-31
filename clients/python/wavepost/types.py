# Made by clients/make.mjs from /v1/openapi.json. Do not change it by hand.
from __future__ import annotations

from pathlib import Path
from typing import Any, Dict, List, Literal, TypeAlias, TypedDict, Union


Active = TypedDict("Active", {"from": "str", "name": "str", "value": "str | None"})


class _AddProxyRequired(TypedDict):
    address: str
    "Such as `socks5://user:password@host:1080`."


class AddProxy(_AddProxyRequired, total=False):
    most: int | None
    "So many numbers go through it at most, for a provider that allows only some."


Address: TypeAlias = str
"A phone number with country code, or a WhatsApp address such as `120363025@g.us`."


class AdminInvite(TypedDict):
    "An invitation to run a channel. Send it with `messages.send_channel_admin_invite`."

    channel: Address
    expires_at: int | None
    name: str


class _AlbumItemRequired(TypedDict):
    file: Media
    "An image or a video."


class AlbumItem(_AlbumItemRequired, total=False):
    caption: str | None


class _AlbumItemAnswerRequired(TypedDict):
    file: MediaAnswer
    "An image or a video."


class AlbumItemAnswer(_AlbumItemAnswerRequired, total=False):
    caption: str | None


class AlbumSize(TypedDict):
    expected_image_count: int
    expected_video_count: int


class AllChanged(TypedDict):
    changed: int
    "Chats that were changed in this call."
    failed: List[ChatFault]
    next: str | None
    "Send this as `after` to go on. Empty when no chat is left."


class _AllChatsRequired(TypedDict):
    change: ToAll
    "What happens to each chat. `clear` and `delete` count on all devices of this number and cannot be undone."


class AllChats(_AllChatsRequired, total=False):
    after: str | None
    "The `next` of the answer before."
    before: int | None
    "Only chats whose newest message is older than this, in unix seconds."
    keep_starred: bool
    "Keep the messages with a star. Only for `clear`."
    kind: str | None
    "Only `person` or `group` chats. All when left out."


class AllFields(TypedDict):
    fields: Dict[str, Any]


class _AnyGraphRequired(TypedDict):
    method: GraphVerb
    "The verb of the request."
    path: str
    "The path below the version. `{number}`, `{account}` and `{catalog}` stand for the ids of this device, as in `{account}/assigned_users`."


class AnyGraph(_AnyGraphRequired, total=False):
    body: Any
    "The JSON to send."
    query: Dict[str, str]
    "What stands behind the question mark."


class _BeginRequired(TypedDict):
    id: str


class Begin(_BeginRequired, total=False):
    "Which bot begins, and with what."

    text: str | None
    "What the bot answers, as if the person had written it. A bot that speaks first needs none."
    variables: Dict[str, Any]
    "Your own values for this conversation."


class _BillRequired(TypedDict):
    currency: str
    "Three letters, such as `BRL`."
    items: List[BillLine]
    reference: str
    "Your own number of the order. `messages.send_order_status` names it again."


class Bill(_BillRequired, total=False):
    digital: bool
    "Nothing has to be delivered."
    discount: float | None
    pay: List[Pay]
    "The ways to pay. Without one the bill only shows what was ordered."
    shipping: float | None
    tax: float | None


class _BillAnswerRequired(TypedDict):
    currency: str
    "Three letters, such as `BRL`."
    digital: bool
    "Nothing has to be delivered."
    items: List[BillLineAnswer]
    pay: List[Pay]
    "The ways to pay. Without one the bill only shows what was ordered."
    reference: str
    "Your own number of the order. `messages.send_order_status` names it again."


class BillAnswer(_BillAnswerRequired, total=False):
    discount: float | None
    shipping: float | None
    tax: float | None


class _BillLineRequired(TypedDict):
    name: str
    price: float
    "For one piece."


class BillLine(_BillLineRequired, total=False):
    code: str | None
    "Your own code of the product."
    quantity: int
    sale_price: float | None
    "Lower than the price, which is then shown crossed out."


class _BillLineAnswerRequired(TypedDict):
    name: str
    price: float
    "For one piece."
    quantity: int


class BillLineAnswer(_BillLineAnswerRequired, total=False):
    code: str | None
    "Your own code of the product."
    sale_price: float | None
    "Lower than the price, which is then shown crossed out."


class Blast(TypedDict):
    content: ContentAnswer
    counts: Counts
    created_at: int
    id: str
    interval_seconds: int
    last_error: str | None
    "Why it stopped by itself, or the last problem."
    name: str
    starts_at: int
    status: str
    "`waiting`, `running`, `paused`, `completed` or `cancelled`."
    updated_at: int


class Blocked(TypedDict):
    blocked_at: int | None
    id: str


Bot = TypedDict("Bot", {"answers": "int", "chats": "Where", "choices": "Choices", "collect_seconds": "int", "created_at": "int", "end_mark": "str | None", "ends_after_minutes": "int", "except": "List[Address]", "gateway_url": "str | None", "goodbye": "str | None", "has_key": "bool", "hours": "HoursAnswer | None", "id": "str", "last_at": "int | None", "last_error": "str | None", "last_error_at": "int | None", "listen": "ListenAnswer | None", "listen_has_key": "bool", "match": "Match", "most_answers_per_hour": "int", "name": "str", "nudge": "NudgeAnswer | None", "on_failure": "str | None", "only": "List[Address]", "only_when_named": "bool", "only_when_they_start": "bool", "pause_words": "List[str]", "paused": "bool", "person_mark": "str | None", "person_words": "List[str]", "quiet_minutes_after_person": "int", "reactions": "bool", "restart_after_minutes": "int", "resume_words": "List[str]", "service": "ServiceAnswer", "split": "bool", "stop_words": "List[str]", "typing": "bool", "typing_seconds": "int", "variables": "Dict[str, Any]", "words": "List[str]"})


class _BucketMetricsRequired(TypedDict):
    waiting: int
    "Files that are only on the disk so far."


class BucketMetrics(_BucketMetricsRequired, total=False):
    error: str | None
    "Why the last attempt failed. Missing while all is well."


class _BucketWishRequired(TypedDict):
    bucket: str
    "The name of the bucket."
    key_id: str
    "The id of the access key."
    secret: str
    "The secret of the access key. Nothing shows it again."


class BucketWish(_BucketWishRequired, total=False):
    endpoint: str | None
    "The address of the server, such as `https://minio.example.com`. Amazon S3 when left out."
    in_path: bool
    "The name of the bucket always stands in the path of the address."
    prefix: str
    "In front of the name of every file, such as `whatsapp/shop`."
    region: str | None
    "Such as `ap-southeast-3`. Your own server rarely needs one."


class Business(TypedDict):
    address: str | None
    categories: List[Category]
    description: str | None
    email: str | None
    hours: List[Opening]
    id: str
    timezone: str | None
    websites: List[str]


class BusinessAddCollection(TypedDict):
    "Put products of this number together under one name."

    name: str
    "At most 30 characters."
    products: List[str]
    "The ids of the products."


class _BusinessAddProductRequired(TypedDict):
    name: str
    "The name of the product, as customers see it."
    pictures: List[Media]
    "1 to 10 pictures, the first one is the cover. WhatsApp takes no product without a picture."


class BusinessAddProduct(_BusinessAddProductRequired, total=False):
    "Add a product to the catalog of this number. The first one makes the catalog too."

    code: str | None
    "The number your business uses for it. No two products share one."
    currency: str | None
    "Three letters, such as `USD`. Needed with a price."
    description: str | None
    "The words under the product."
    hidden: bool | None
    "Keep it in the catalog without showing it to anybody."
    price: float | None
    "Such as `12.5`. A product may go without a price."
    sale_price: float | None
    "The lower price, in the same units as `price`."
    url: str | None
    "Page of the product in your shop."


class BusinessChange(TypedDict, total=False):
    "Change the business profile of this number. Only the fields you send change."

    address: str | None
    "The street and town of the business."
    cart: bool | None
    "Whether people can put products in a cart and order them."
    categories: List[str] | None
    "The ids of what kind of business this is, as in `business.get`."
    description: str | None
    "What the business does, as its profile shows it."
    email: str | None
    "The mail address customers see."
    hours: List[NewOpening] | None
    "When the business is open. An empty list takes the hours away."
    hours_note: str | None
    "A line below the hours, such as \"Closed on holidays\"."
    latitude: float | None
    "Degrees north, below zero for south."
    longitude: float | None
    "Degrees east, below zero for west."
    timezone: str | None
    "The time zone of the hours, such as `Europe/London`."
    websites: List[str] | None
    "The pages of the business."


class Busy(TypedDict):
    device: str
    id: str
    "A chat, or a person."
    messages: int
    name: str | None


class ButtonReply(TypedDict):
    "Answers with its text. `id` comes back in the webhook."

    id: str
    text: str
    type: Literal["reply"]


class ButtonUrl(TypedDict):
    "Opens a web page."

    text: str
    type: Literal["url"]
    url: str


class ButtonCall(TypedDict):
    "Calls a phone number."

    phone: str
    text: str
    type: Literal["call"]


class ButtonCopy(TypedDict):
    "Copies a code to the clipboard."

    code: str
    text: str
    type: Literal["copy"]


class ButtonPix(TypedDict):
    "Pays with Pix, which only phones in Brazil can. It copies the key, and WhatsApp allows no other button beside it."

    key: str
    key_type: PixKind
    name: str
    "Who gets the money, as people see it."
    type: Literal["pix"]


class ButtonOther(TypedDict):
    "Any other button of WhatsApp, by the name and the parameters it has in WhatsApp's protocol."

    name: str
    params: Any
    type: Literal["other"]


Button: TypeAlias = Union["ButtonReply", "ButtonUrl", "ButtonCall", "ButtonCopy", "ButtonPix", "ButtonOther"]


Call = TypedDict("Call", {"answered_at": "int | None", "auto_rejected": "bool", "direction": "str", "ended_at": "int | None", "from": "str", "group": "str | None", "id": "str", "platform": "str | None", "reason": "str | None", "recording_id": "str | None", "started_at": "int", "state": "str", "version": "str | None", "video": "bool"})


class CallLink(TypedDict, total=False):
    "Make a link that starts a call for whoever opens it."

    video: bool
    "A link for calls with pictures."


class CallWords(TypedDict):
    "What each side of a recorded call said."

    ours: str
    "This number."
    theirs: str
    "The other person."


class Calls(TypedDict):
    calls: List[Call]
    "Newest first."
    total: int


class _CardRequired(TypedDict):
    buttons: List[Button]
    file: Media
    "An image or a video."
    text: str


class Card(_CardRequired, total=False):
    footer: str | None
    title: str


class _CardAnswerRequired(TypedDict):
    buttons: List[Button]
    file: MediaAnswer
    "An image or a video."
    text: str
    title: str


class CardAnswer(_CardAnswerRequired, total=False):
    footer: str | None


class Carried(TypedDict):
    "What came in with one number."

    files: int
    id: str
    messages: int
    not_sent: int
    "Messages that waited when the file was made. They are marked as failed, because they may have gone out since."
    paused_blasts: int
    "Blasts that ran when the file was made. They are paused."
    phone: str | None


class Category(TypedDict):
    id: str
    name: str


class Change(TypedDict):
    "What happened to one person in a request about several."

    error: str | None
    "WhatsApp's code when it refused: 403 privacy, 408 left recently, 409 already there, 419 group full."
    id: str
    invite_code: str | None
    "Send this code in a private invitation when the person cannot be added directly."
    invite_expires_at: int | None
    ok: bool


class ChangeSettings(TypedDict):
    settings: Dict[str, str | None]
    "Such as `{\"WAVEPOST_KEEP_FILES_DAYS\": \"90\"}`. `null` takes a setting away. docs/settings.md lists all of them."


class ChangeShop(TypedDict, total=False):
    is_cart_enabled: bool | None
    "People can put products into a cart."
    is_catalog_visible: bool | None
    "People see the catalog on the profile."


class Channel(TypedDict):
    created_at: int | None
    description: str | None
    followers: int | None
    "Empty when WhatsApp does not say."
    id: str
    link: str | None
    muted: bool | None
    name: str
    picture_url: str | None
    role: str | None
    "`owner`, `admin`, `subscriber` or `guest`."
    state: str
    "`active`, `suspended` or `geosuspended`."
    verified: bool


class _ChannelCreateRequired(TypedDict):
    name: str
    "The name of the channel."


class ChannelCreate(_ChannelCreateRequired, total=False):
    "Create a channel."

    description: str | None
    "What the channel is about."


class ChannelMessage(TypedDict):
    forwards: int | None
    id: str | None
    kind: str
    reactions: List[Count]
    server_id: int
    "The number other channel operations use to name this message."
    text: str | None
    timestamp: int
    views: int | None


class ChannelTeam(TypedDict):
    admins: int | None
    "Only admins are told."
    names_shown: bool | None
    "Whether posts can show which admin wrote them."
    own_name: str | None
    "The name this number shows as an admin."


class _ChatRequired(TypedDict):
    archived: bool
    disappearing_seconds: int
    id: str
    kind: str
    "`person`, `group`, `channel` or `list`."
    last_at: int | None
    last_by_bot: bool
    "A bot wrote the newest message."
    last_from_me: bool | None
    last_kind: str | None
    last_text: str | None
    "The start of the newest message. A blast does not take the place of what was said before it."
    muted_until: int | None
    "-1 for always."
    name: str | None
    pinned: bool
    unread: int
    waits_for_person: bool
    "Somebody asked for a person, or the bot did, and nobody of your side has written since."


class Chat(_ChatRequired, total=False):
    labels: List[OnChat]
    "The labels of WhatsApp Business on this chat."
    last_state: str | None
    "How far your own newest message is, as in the `state` of a message."
    picture_url: str | None
    "With `pictures`: the address of the picture. It works for some days."


class ChatFault(TypedDict):
    chat: str
    error: str


class Chats(TypedDict):
    chats: List[Chat]
    "Pinned chats first, then by the time of the newest message. A blast does not move a chat."
    total: int


class CheckProxy(TypedDict, total=False):
    proxy: str | None
    "Try this address instead of the one in use."


class Checked(TypedDict):
    "What a trial of a proxy found."

    error: str | None
    exit: Exit | None
    "The address the proxy leaves from, and its country."
    reachable: bool
    status: int | None
    "The HTTP status WhatsApp Web answered with."
    through: str | None
    "The proxy that was tried, without its name and password. Nothing for a direct connection."
    took_ms: int


class _Checked2Required(TypedDict):
    business_name: str | None
    id: str
    is_business: bool
    lid: str | None
    on_whatsapp: bool
    phone: str | None
    username: str | None


class Checked2(_Checked2Required, total=False):
    verified_level: str | None
    "How far WhatsApp vouches for the name of a business: `high` or `low`. Nothing when it does not say."


Choices: TypeAlias = Union["Literal[\"list\", \"poll\"]", "Literal[\"numbers\"]", "Literal[\"buttons\"]"]
"How the answers to pick from look in the chat."


class _CloudAccountRequired(TypedDict):
    account_id: str
    catalog_id: str | None
    phone_number_id: str
    since: int
    verify_token: str
    "Meta asks for this word when you enter the address of the webhook in its dashboard."
    version: str
    webhook: str
    "Where Meta has to send its webhooks. Without `gateway` it is only the path."


class CloudAccount(_CloudAccountRequired, total=False):
    "The official account of a device, without its secrets."

    number: CloudNumber | None
    "The number as Meta describes it now. Missing when Meta did not answer."
    server: str | None
    "The address in place of Meta's own, when `cloud.connect` got one."
    todo: str | None
    "What still has to be done, in a sentence. Missing when all is well."


class _CloudFlowRequired(TypedDict):
    categories: List[str]
    id: str
    name: str | None
    status: str | None
    "`DRAFT`, `PUBLISHED`, `DEPRECATED`, `BLOCKED` or `THROTTLED`."
    validation_errors: List[Any]
    "What is wrong with its screens, as Meta says it."


class CloudFlow(_CloudFlowRequired, total=False):
    "A form of several screens (a WhatsApp Flow) at Meta."

    endpoint_uri: str | None
    "Where phones ask for the next screen."
    preview: Any
    "Shows the flow in a browser, for 30 days."


class _CloudFlowPageRequired(TypedDict):
    items: List[CloudFlow]


class CloudFlowPage(_CloudFlowPageRequired, total=False):
    "One page of what Meta has. `after` opens the next one."

    after: str | None
    "Send this as `after` to get the next page. Missing on the last one."


class _CloudMadeRequired(TypedDict):
    id: str


class CloudMade(_CloudMadeRequired, total=False):
    "What Meta gives back after something was made there."

    category: str | None
    status: str | None
    validation_errors: List[Any]


class _CloudMediaRequired(TypedDict):
    id: str


class CloudMedia(_CloudMediaRequired, total=False):
    "A file that Meta keeps for 30 days."

    file_size: Any
    mime_type: str | None
    sha256: str | None


class CloudNumber(TypedDict):
    "A phone number at Meta."

    code_verification_status: str | None
    display_phone_number: str | None
    id: str
    messaging_limit_tier: str | None
    "How many people a day this number may write to first, such as `TIER_1K`."
    name_status: str | None
    platform_type: str | None
    "`CLOUD_API` once the number is registered."
    quality_rating: str | None
    "`GREEN`, `YELLOW`, `RED` or `UNKNOWN`: what people think of the messages."
    status: str | None
    "Such as `CONNECTED`, `PENDING` or `BANNED`."
    throughput: Any
    verified_name: str | None
    "The name that people see."


class _CloudNumberPageRequired(TypedDict):
    items: List[CloudNumber]


class CloudNumberPage(_CloudNumberPageRequired, total=False):
    "One page of what Meta has. `after` opens the next one."

    after: str | None
    "Send this as `after` to get the next page. Missing on the last one."


class _CloudQrCodeRequired(TypedDict):
    code: str
    deep_link_url: str | None
    prefilled_message: str | None


class CloudQrCode(_CloudQrCodeRequired, total=False):
    "A QR code and a link that open a chat with a text already written."

    qr_image_url: str | None
    "The picture of the QR code."


class _CloudQrCodePageRequired(TypedDict):
    items: List[CloudQrCode]


class CloudQrCodePage(_CloudQrCodePageRequired, total=False):
    "One page of what Meta has. `after` opens the next one."

    after: str | None
    "Send this as `after` to get the next page. Missing on the last one."


class CloudShop(TypedDict):
    "The shop of the number."

    id: str | None
    is_cart_enabled: bool | None
    "People can put products into a cart."
    is_catalog_visible: bool | None
    "People see the catalog on the profile."


class _CloudTemplateRequired(TypedDict):
    category: str | None
    "`MARKETING`, `UTILITY` or `AUTHENTICATION`."
    components: List[Any]
    "Its parts, in Meta's own form."
    id: str
    language: str | None
    name: str
    status: str | None
    "`APPROVED`, `PENDING`, `REJECTED`, `PAUSED` or `DISABLED`."


class CloudTemplate(_CloudTemplateRequired, total=False):
    "A template at Meta."

    quality_score: Any
    rejected_reason: str | None
    "Why Meta did not approve it."


class _CloudTemplatePageRequired(TypedDict):
    items: List[CloudTemplate]


class CloudTemplatePage(_CloudTemplatePageRequired, total=False):
    "One page of what Meta has. `after` opens the next one."

    after: str | None
    "Send this as `after` to get the next page. Missing on the last one."


class CloudToken(TypedDict):
    "The token that a customer's sign-up gives you."

    token: str
    "Send it with `cloud.connect`. Nothing shows it again."


class _CloudWishRequired(TypedDict):
    account_id: str
    "The id of the WhatsApp Business account that the number belongs to."
    app_secret: str
    "The secret of your app at Meta. It proves that a webhook really comes from Meta."
    phone_number_id: str
    "Meta's id of the phone number, a long number that is not the phone number itself."
    token: str
    "The access token of a system user, with the rights `whatsapp_business_messaging` and `whatsapp_business_management`. Nothing shows it again."


class CloudWish(_CloudWishRequired, total=False):
    "It has no `Debug`, so the token and the secret cannot end up in a log."

    catalog_id: str | None
    "The id of the catalog whose products this number shows."
    gateway: str | None
    "Where Meta reaches this gateway, such as `https://whatsapp.example.com`. With it, WavePost points the webhook of the number here by itself, and you change nothing in Meta's dashboard."
    server: str | None
    "Another address for Meta's API, for a proxy of your own or for tests."
    version: str | None
    "The version of Meta's API, such as `v27.0`. The newest one that this WavePost knows when left out."


CodeBy: TypeAlias = Literal["sms", "voice"]


class _CodeCheckedRequired(TypedDict):
    ok: bool
    "True once. The same code never works a second time."
    tries_left: int
    "How often the person can still try this code."


class CodeChecked(_CodeCheckedRequired, total=False):
    reason: str | None
    "`wrong`, `expired`, `too_many_tries` or `no_code`, when it is not right."


class CodeSent(TypedDict):
    again_at: int
    "When this person can get another code."
    expires_at: int
    message_id: str
    to: str


class CodeTemplate(TypedDict):
    "A template at Meta for login codes."

    language: str
    "The language of the template as Meta writes it, such as `en` or `pt_BR`."
    name: str


class Collection(TypedDict):
    id: str | None
    more: bool
    "There may be more products than `products_limit` let through."
    name: str | None
    products: List[Product]


class CollectionState(TypedDict):
    id: str
    review: str | None
    "What WhatsApp decided about it: `approved`, `pending` or `rejected`."


class Collections(TypedDict):
    collections: List[Collection]
    next: str | None


class _CommunityCreateRequired(TypedDict):
    name: str
    "The name of the community."


class CommunityCreate(_CommunityCreateRequired, total=False):
    "Create a community."

    approve_members: bool
    "People need approval before they join."
    description: str | None
    "What the community is about."
    members_can_add_groups: bool
    "Members may add groups without being admin."


class Condition(TypedDict):
    facts: List[Fact]
    next: str | None
    state: Mood
    "The worst of the facts."
    summary: str


class _ConnectionRequired(TypedDict):
    account_id: int
    "The number in the address of Chatwoot, after `/accounts/`."
    api_messages: bool
    "Also show what your programs send over the API. Each person they write to gets a conversation."
    created_at: int | None
    device: str
    from_environment: bool
    "It comes from the environment of the gateway, and is changed there."
    gateway: str | None
    "Where Chatwoot reaches this gateway, such as `https://whatsapp.example.com`."
    has_secret: bool
    has_token: bool
    inbox_id: int | None
    "The inbox to use. Left out, one is made."
    inbox_name: str | None
    "The name of an inbox that is made."
    keep_deleted: bool
    "Leave a message on WhatsApp when an agent deletes it in Chatwoot."
    keep_unread: bool
    "Leave a chat unread on WhatsApp when an agent answers it."
    language: Language
    "The language of what the gateway itself writes to the agents: `en`, `id`, `pt` or `es`."
    link_page: bool
    "When the number is no longer linked, tell the agent who answers a link that links it again. Whoever reads that conversation in Chatwoot can use it, once. The browser of an agent has to reach `gateway` for it."
    new_conversation: bool
    "Start a new conversation when the last one is resolved. Otherwise that one opens again."
    no_previews: bool
    "Send links without a preview."
    paused: bool
    pending: bool
    "New conversations wait as pending, for a bot to look at them first."
    phone_as_note: bool
    "Show what is written on the phone as a private note, and not as an answer."
    secret: str | None
    "Proves that a request comes from Chatwoot. Taken from the inbox when you leave it out. Never shown again."
    sign: bool
    "Write the name of the agent above each answer."
    skip_chats: List[Address]
    "Chats that stay out of Chatwoot."
    skip_groups: bool
    take_over: bool
    "Point the inbox here, also when it sends its messages to another address now."
    token: str | None
    "The access token of an administrator, from the profile settings of Chatwoot. Never shown again."
    updated_at: int | None
    url: str
    "Where Chatwoot is, such as `https://chat.example.com`."
    webhook_url: str | None
    "Where the inbox sends the answers of the agents."


class Connection(_ConnectionRequired, total=False):
    "How a number is connected to an inbox of Chatwoot."

    last: Last | None
    "How the newest message to Chatwoot went."


class _ContactRequired(TypedDict):
    blocked: bool
    "This number blocked the person."
    favorite: bool
    "A favourite in the app on the phone."
    id: str
    lid: str | None
    "WhatsApp's hidden id of this person."
    name: str | None
    "The best name known: from the address book, or else the one the person chose."
    note: str | None
    "Your own note. WhatsApp never sees it."
    own_name: str | None
    "The name the person chose."
    saved: bool
    "In the address book of the phone."
    saved_name: str | None
    "From the address book of the phone."
    username: str | None


class Contact(_ContactRequired, total=False):
    fields: Dict[str, Any]
    "Your own fields, such as a customer number. WhatsApp never sees them."
    labels: List[OnChat]
    "The labels of WhatsApp Business on the chat with this person."
    phone_note: str | None
    "The note somebody wrote in the WhatsApp Business app."


class _ContactCardRequired(TypedDict):
    name: str


class ContactCard(_ContactCardRequired, total=False):
    email: str | None
    organization: str | None
    phone: str | None
    "Phone number with country code. The person can then be opened in WhatsApp with one tap."
    url: str | None
    vcard: str | None
    "A complete vCard. It replaces the other fields."


class ContactCheck(TypedDict):
    "Check which numbers are on WhatsApp."

    phones: List[Address]
    "At most 500 at a time."


class Contacts(TypedDict):
    contacts: List[Contact]
    total: int


class _ContentTextRequired(TypedDict):
    text: str
    type: Literal["text"]


class ContentText(_ContentTextRequired, total=False):
    link_preview: bool
    "Show a preview of the first link in the text."


class _ContentLinkRequired(TypedDict):
    type: Literal["link"]
    url: str


class ContentLink(_ContentLinkRequired, total=False):
    description: str | None
    picture: Media | None
    text: str | None
    "Text above the link."
    title: str | None


class _ContentImageRequired(TypedDict):
    file: Media
    type: Literal["image"]


class ContentImage(_ContentImageRequired, total=False):
    caption: str | None
    compress: bool
    "Shrink it to 1600 pixels first, like the phone app does."
    view_once: bool


class _ContentVideoRequired(TypedDict):
    file: Media
    type: Literal["video"]


class ContentVideo(_ContentVideoRequired, total=False):
    caption: str | None
    compress: bool
    "Shrink it to 1280 pixels first, like the phone app does."
    view_once: bool


class _ContentGifRequired(TypedDict):
    file: Media
    type: Literal["gif"]


class ContentGif(_ContentGifRequired, total=False):
    caption: str | None


class ContentVideoNote(TypedDict):
    file: Media
    type: Literal["video_note"]


class _ContentVoiceRequired(TypedDict):
    file: Media
    type: Literal["voice"]


class ContentVoice(_ContentVoiceRequired, total=False):
    view_once: bool


class ContentAudio(TypedDict):
    file: Media
    type: Literal["audio"]


class _ContentDocumentRequired(TypedDict):
    file: Media
    type: Literal["document"]


class ContentDocument(_ContentDocumentRequired, total=False):
    caption: str | None


class ContentSticker(TypedDict):
    file: Media
    type: Literal["sticker"]


class _ContentLocationRequired(TypedDict):
    latitude: float
    longitude: float
    type: Literal["location"]


class ContentLocation(_ContentLocationRequired, total=False):
    address: str | None
    name: str | None
    picture: Media | None
    "Shown on the message in place of the map."
    url: str | None


class _ContentLiveLocationRequired(TypedDict):
    latitude: float
    longitude: float
    type: Literal["live_location"]


class ContentLiveLocation(_ContentLiveLocationRequired, total=False):
    accuracy_meters: int | None
    caption: str | None
    heading: int | None
    "Direction in degrees from north."
    picture: Media | None
    "Shown on the message in place of the map."
    sequence: int
    "Counts up with every update of the same live location."
    speed: float | None
    "Meters per second."


class ContentContacts(TypedDict):
    contacts: List[ContactCard]
    type: Literal["contacts"]


class _ContentPollRequired(TypedDict):
    options: List[str]
    "2 to 12 answers."
    question: str
    type: Literal["poll"]


class ContentPoll(_ContentPollRequired, total=False):
    choices: int
    "How many answers one person may pick. One when left out."
    ends_at: int | None
    "When the voting ends, in seconds since 1970. A vote after it does not count."
    hidden_voters: bool
    "The people in the chat do not see who voted for what. You still do."


class ContentQuiz(TypedDict):
    correct: str
    "The right answer, written exactly like in `options`."
    options: List[str]
    question: str
    type: Literal["quiz"]


class _ContentEventRequired(TypedDict):
    name: str
    starts_at: int
    "Unix time in seconds."
    type: Literal["event"]


class ContentEvent(_ContentEventRequired, total=False):
    canceled: bool
    "Set when it was called off, which `messages.call_off` does."
    description: str | None
    ends_at: int | None
    extra_guests: bool
    "Let people bring guests."
    join_link: str | None
    place: Place | None


class _ContentListRequired(TypedDict):
    button: str
    "The text on the button that opens the list."
    sections: List[ListSection]
    text: str
    type: Literal["list"]


class ContentList(_ContentListRequired, total=False):
    footer: str | None
    title: str | None


class _ContentButtonsRequired(TypedDict):
    buttons: List[Button]
    text: str
    type: Literal["buttons"]


class ContentButtons(_ContentButtonsRequired, total=False):
    file: Media | None
    footer: str | None
    title: str | None


class _ContentCarouselRequired(TypedDict):
    cards: List[Card]
    "2 to 10 cards."
    text: str
    type: Literal["carousel"]


class ContentCarousel(_ContentCarouselRequired, total=False):
    footer: str | None


class _ContentProductRequired(TypedDict):
    owner: Address
    "The business that owns the catalog."
    product_id: str
    title: str
    type: Literal["product"]


class ContentProduct(_ContentProductRequired, total=False):
    currency: str | None
    "Three letters, such as `USD`."
    description: str | None
    file: Media | None
    footer: str | None
    price: float | None
    sale_price: float | None
    "Lower than the price, which is then shown crossed out."
    text: str | None
    url: str | None


class _ContentProductsRequired(TypedDict):
    button: str
    "The text on the button that opens the list."
    owner: Address
    "The business that owns the catalog."
    sections: List[ProductGroup]
    "At most 30 products in all. The picture of the first one is on the message."
    text: str
    type: Literal["products"]


class ContentProducts(_ContentProductsRequired, total=False):
    footer: str | None
    title: str | None


class _ContentCatalogRequired(TypedDict):
    owner: Address
    "The business that owns the catalog."
    title: str
    type: Literal["catalog"]


class ContentCatalog(_ContentCatalogRequired, total=False):
    description: str | None
    file: Media | None
    footer: str | None
    text: str | None


class _ContentOrderRequired(TypedDict):
    order: str
    "The id of the order."
    token: str
    "Opens the order. WhatsApp makes it together with the id."
    type: Literal["order"]


class ContentOrder(_ContentOrderRequired, total=False):
    currency: str | None
    items: int | None
    "How many products."
    seller: str | None
    "The business that sells them."
    text: str | None
    title: str | None
    total_1000: int | None
    "The total times 1000."


class _ContentBillRequired(TypedDict):
    bill: Bill
    text: str
    type: Literal["bill"]


class ContentBill(_ContentBillRequired, total=False):
    file: Media | None
    "An image above it."
    footer: str | None


class _ContentOrderStatusRequired(TypedDict):
    reference: str
    "The `reference` of the bill."
    status: OrderStep
    text: str
    type: Literal["order_status"]


class ContentOrderStatus(_ContentOrderStatusRequired, total=False):
    footer: str | None
    note: str | None
    "Why, such as the reason it was cancelled."


class _ContentInvoiceRequired(TypedDict):
    file: Media
    type: Literal["invoice"]


class ContentInvoice(_ContentInvoiceRequired, total=False):
    note: str | None
    token: str | None
    "Your own number of the invoice."


class _ContentPaymentRequestRequired(TypedDict):
    amount: float
    currency: str
    "Three letters, such as `INR`."
    type: Literal["payment_request"]


class ContentPaymentRequest(_ContentPaymentRequestRequired, total=False):
    expires_at: int | None
    "Unix time in seconds."
    note: str | None


class _ContentScheduledCallRequired(TypedDict):
    starts_at: int
    "Unix time in seconds."
    title: str
    type: Literal["scheduled_call"]


class ContentScheduledCall(_ContentScheduledCallRequired, total=False):
    canceled: bool
    "Set when it was called off, which `messages.call_off` does."
    video: bool


class _ContentChannelInviteRequired(TypedDict):
    channel: Address
    name: str
    type: Literal["channel_invite"]


class ContentChannelInvite(_ContentChannelInviteRequired, total=False):
    caption: str | None
    picture: Media | None
    "The picture on the card."


class ContentRaw(TypedDict):
    message: Any
    "Such as `{\"extendedTextMessage\": {\"text\": \"Hello\"}}`. Bytes are base64. It goes out as it is, without mentions or an answer added."
    type: Literal["raw"]


class _ContentGroupInviteRequired(TypedDict):
    code: str
    "The code at the end of the invite link, or the one a group operation returned for this person."
    group: Address
    name: str
    type: Literal["group_invite"]


class ContentGroupInvite(_ContentGroupInviteRequired, total=False):
    caption: str | None
    expires_at: int | None


class _ContentChannelAdminInviteRequired(TypedDict):
    channel: Address
    name: str
    type: Literal["channel_admin_invite"]


class ContentChannelAdminInvite(_ContentChannelAdminInviteRequired, total=False):
    caption: str | None
    expires_at: int | None


class ContentAlbum(TypedDict):
    items: List[AlbumItem]
    "2 to 30 images or videos."
    type: Literal["album"]


class ContentPhoneRequest(TypedDict):
    type: Literal["phone_request"]


class _ContentLocationRequestRequired(TypedDict):
    text: str
    type: Literal["location_request"]


class ContentLocationRequest(_ContentLocationRequestRequired, total=False):
    footer: str | None


class _ContentTemplateRequired(TypedDict):
    language: str
    "The language of the template as Meta writes it, such as `id` or `en_US`."
    name: str
    type: Literal["template"]


class ContentTemplate(_ContentTemplateRequired, total=False):
    components: List[Any]
    "What fills the blanks, in Meta's own form: `[{\"type\": \"body\", \"parameters\": [{\"type\": \"text\", \"text\": \"Ben\"}]}]`."


class _ContentFlowRequired(TypedDict):
    button: str
    "The text on the button that opens the form."
    flow: str
    "The id of the flow, or its name."
    text: str
    type: Literal["flow"]


class ContentFlow(_ContentFlowRequired, total=False):
    data: Any
    "What the first screen gets to show."
    draft: bool
    "Send a flow that is not published yet, to try it."
    footer: str | None
    screen: str | None
    "The first screen. Without it, the endpoint of the flow is asked."
    title: str | None
    token: str | None
    "Your own word for this one form. It comes back with the answers."


class _ContentOtherRequired(TypedDict):
    kind: str
    type: Literal["other"]


class ContentOther(_ContentOtherRequired, total=False):
    "A message this version cannot describe. Its text, when it has one, is still there."

    text: str | None


class ContentUnreadable(TypedDict):
    "A message that came without its words. `reason` is `waiting` when WhatsApp was asked to send it again, `view_once` when it can only be opened on the phone, `phone_only` for other messages that WhatsApp keeps to the phone, and `fault` when it broke WavePost. When the words come later, they take this place."

    reason: str
    type: Literal["unreadable"]


class _ContentChoiceRequired(TypedDict):
    id: str
    text: str
    type: Literal["choice"]


_ContentChoiceOptional = TypedDict("_ContentChoiceOptional", {"description": "str | None", "from": "str"}, total=False)


class ContentChoice(_ContentChoiceRequired, _ContentChoiceOptional):
    pass


Content: TypeAlias = Union["ContentText", "ContentLink", "ContentImage", "ContentVideo", "ContentGif", "ContentVideoNote", "ContentVoice", "ContentAudio", "ContentDocument", "ContentSticker", "ContentLocation", "ContentLiveLocation", "ContentContacts", "ContentPoll", "ContentQuiz", "ContentEvent", "ContentList", "ContentButtons", "ContentCarousel", "ContentProduct", "ContentProducts", "ContentCatalog", "ContentOrder", "ContentBill", "ContentOrderStatus", "ContentInvoice", "ContentPaymentRequest", "ContentScheduledCall", "ContentChannelInvite", "ContentRaw", "ContentGroupInvite", "ContentChannelAdminInvite", "ContentAlbum", "ContentPhoneRequest", "ContentLocationRequest", "ContentTemplate", "ContentFlow", "ContentOther", "ContentUnreadable", "ContentChoice"]


class ContentAnswerText(TypedDict):
    link_preview: bool
    "Show a preview of the first link in the text."
    text: str
    type: Literal["text"]


class ContentAnswerLink(TypedDict):
    description: str | None
    picture: MediaAnswer | None
    text: str | None
    "Text above the link."
    title: str | None
    type: Literal["link"]
    url: str


class ContentAnswerImage(TypedDict):
    caption: str | None
    compress: bool
    "Shrink it to 1600 pixels first, like the phone app does."
    file: MediaAnswer
    type: Literal["image"]
    view_once: bool


class ContentAnswerVideo(TypedDict):
    caption: str | None
    compress: bool
    "Shrink it to 1280 pixels first, like the phone app does."
    file: MediaAnswer
    type: Literal["video"]
    view_once: bool


class ContentAnswerGif(TypedDict):
    caption: str | None
    file: MediaAnswer
    type: Literal["gif"]


class ContentAnswerVideoNote(TypedDict):
    file: MediaAnswer
    type: Literal["video_note"]


class ContentAnswerVoice(TypedDict):
    file: MediaAnswer
    type: Literal["voice"]
    view_once: bool


class ContentAnswerAudio(TypedDict):
    file: MediaAnswer
    type: Literal["audio"]


class ContentAnswerDocument(TypedDict):
    caption: str | None
    file: MediaAnswer
    type: Literal["document"]


class ContentAnswerSticker(TypedDict):
    file: MediaAnswer
    type: Literal["sticker"]


class _ContentAnswerLocationRequired(TypedDict):
    address: str | None
    latitude: float
    longitude: float
    name: str | None
    type: Literal["location"]
    url: str | None


class ContentAnswerLocation(_ContentAnswerLocationRequired, total=False):
    picture: MediaAnswer | None
    "Shown on the message in place of the map."


class _ContentAnswerLiveLocationRequired(TypedDict):
    accuracy_meters: int | None
    caption: str | None
    heading: int | None
    "Direction in degrees from north."
    latitude: float
    longitude: float
    sequence: int
    "Counts up with every update of the same live location."
    speed: float | None
    "Meters per second."
    type: Literal["live_location"]


class ContentAnswerLiveLocation(_ContentAnswerLiveLocationRequired, total=False):
    picture: MediaAnswer | None
    "Shown on the message in place of the map."


class ContentAnswerContacts(TypedDict):
    contacts: List[ContactCard]
    type: Literal["contacts"]


class _ContentAnswerPollRequired(TypedDict):
    choices: int
    "How many answers one person may pick. One when left out."
    options: List[str]
    "2 to 12 answers."
    question: str
    type: Literal["poll"]


class ContentAnswerPoll(_ContentAnswerPollRequired, total=False):
    ends_at: int | None
    "When the voting ends, in seconds since 1970. A vote after it does not count."
    hidden_voters: bool
    "The people in the chat do not see who voted for what. You still do."


class ContentAnswerQuiz(TypedDict):
    correct: str
    "The right answer, written exactly like in `options`."
    options: List[str]
    question: str
    type: Literal["quiz"]


class _ContentAnswerEventRequired(TypedDict):
    description: str | None
    ends_at: int | None
    extra_guests: bool
    "Let people bring guests."
    join_link: str | None
    name: str
    place: Place | None
    starts_at: int
    "Unix time in seconds."
    type: Literal["event"]


class ContentAnswerEvent(_ContentAnswerEventRequired, total=False):
    canceled: bool
    "Set when it was called off, which `messages.call_off` does."


class ContentAnswerList(TypedDict):
    button: str
    "The text on the button that opens the list."
    footer: str | None
    sections: List[ListSectionAnswer]
    text: str
    title: str | None
    type: Literal["list"]


class ContentAnswerButtons(TypedDict):
    buttons: List[Button]
    file: MediaAnswer | None
    footer: str | None
    text: str
    title: str | None
    type: Literal["buttons"]


class ContentAnswerCarousel(TypedDict):
    cards: List[CardAnswer]
    "2 to 10 cards."
    footer: str | None
    text: str
    type: Literal["carousel"]


class _ContentAnswerProductRequired(TypedDict):
    currency: str | None
    "Three letters, such as `USD`."
    description: str | None
    file: MediaAnswer | None
    footer: str | None
    owner: Address
    "The business that owns the catalog."
    price: float | None
    product_id: str
    text: str | None
    title: str
    type: Literal["product"]
    url: str | None


class ContentAnswerProduct(_ContentAnswerProductRequired, total=False):
    sale_price: float | None
    "Lower than the price, which is then shown crossed out."


class ContentAnswerProducts(TypedDict):
    button: str
    "The text on the button that opens the list."
    footer: str | None
    owner: Address
    "The business that owns the catalog."
    sections: List[ProductGroupAnswer]
    "At most 30 products in all. The picture of the first one is on the message."
    text: str
    title: str | None
    type: Literal["products"]


class ContentAnswerCatalog(TypedDict):
    description: str | None
    file: MediaAnswer | None
    footer: str | None
    owner: Address
    "The business that owns the catalog."
    text: str | None
    title: str
    type: Literal["catalog"]


class ContentAnswerOrder(TypedDict):
    currency: str | None
    items: int | None
    "How many products."
    order: str
    "The id of the order."
    seller: str | None
    "The business that sells them."
    text: str | None
    title: str | None
    token: str
    "Opens the order. WhatsApp makes it together with the id."
    total_1000: int | None
    "The total times 1000."
    type: Literal["order"]


class ContentAnswerBill(TypedDict):
    bill: BillAnswer
    file: MediaAnswer | None
    "An image above it."
    footer: str | None
    text: str
    type: Literal["bill"]


class ContentAnswerOrderStatus(TypedDict):
    footer: str | None
    note: str | None
    "Why, such as the reason it was cancelled."
    reference: str
    "The `reference` of the bill."
    status: OrderStep
    text: str
    type: Literal["order_status"]


class ContentAnswerInvoice(TypedDict):
    file: MediaAnswer
    note: str | None
    token: str | None
    "Your own number of the invoice."
    type: Literal["invoice"]


class ContentAnswerPaymentRequest(TypedDict):
    amount: float
    currency: str
    "Three letters, such as `INR`."
    expires_at: int | None
    "Unix time in seconds."
    note: str | None
    type: Literal["payment_request"]


class _ContentAnswerScheduledCallRequired(TypedDict):
    starts_at: int
    "Unix time in seconds."
    title: str
    type: Literal["scheduled_call"]
    video: bool


class ContentAnswerScheduledCall(_ContentAnswerScheduledCallRequired, total=False):
    canceled: bool
    "Set when it was called off, which `messages.call_off` does."


class ContentAnswerChannelInvite(TypedDict):
    caption: str | None
    channel: Address
    name: str
    picture: MediaAnswer | None
    "The picture on the card."
    type: Literal["channel_invite"]


class ContentAnswerRaw(TypedDict):
    message: Any
    "Such as `{\"extendedTextMessage\": {\"text\": \"Hello\"}}`. Bytes are base64. It goes out as it is, without mentions or an answer added."
    type: Literal["raw"]


class ContentAnswerGroupInvite(TypedDict):
    caption: str | None
    code: str
    "The code at the end of the invite link, or the one a group operation returned for this person."
    expires_at: int | None
    group: Address
    name: str
    type: Literal["group_invite"]


class ContentAnswerChannelAdminInvite(TypedDict):
    caption: str | None
    channel: Address
    expires_at: int | None
    name: str
    type: Literal["channel_admin_invite"]


class ContentAnswerAlbum(TypedDict):
    items: List[AlbumItemAnswer]
    "2 to 30 images or videos."
    type: Literal["album"]


class ContentAnswerPhoneRequest(TypedDict):
    type: Literal["phone_request"]


class ContentAnswerLocationRequest(TypedDict):
    footer: str | None
    text: str
    type: Literal["location_request"]


class ContentAnswerTemplate(TypedDict):
    components: List[Any]
    "What fills the blanks, in Meta's own form: `[{\"type\": \"body\", \"parameters\": [{\"type\": \"text\", \"text\": \"Ben\"}]}]`."
    language: str
    "The language of the template as Meta writes it, such as `id` or `en_US`."
    name: str
    type: Literal["template"]


class ContentAnswerFlow(TypedDict):
    button: str
    "The text on the button that opens the form."
    data: Any
    "What the first screen gets to show."
    draft: bool
    "Send a flow that is not published yet, to try it."
    flow: str
    "The id of the flow, or its name."
    footer: str | None
    screen: str | None
    "The first screen. Without it, the endpoint of the flow is asked."
    text: str
    title: str | None
    token: str | None
    "Your own word for this one form. It comes back with the answers."
    type: Literal["flow"]


class ContentAnswerOther(TypedDict):
    "A message this version cannot describe. Its text, when it has one, is still there."

    kind: str
    text: str | None
    type: Literal["other"]


class ContentAnswerUnreadable(TypedDict):
    "A message that came without its words. `reason` is `waiting` when WhatsApp was asked to send it again, `view_once` when it can only be opened on the phone, `phone_only` for other messages that WhatsApp keeps to the phone, and `fault` when it broke WavePost. When the words come later, they take this place."

    reason: str
    type: Literal["unreadable"]


ContentAnswerChoice = TypedDict("ContentAnswerChoice", {"description": "str | None", "from": "str", "id": "str", "text": "str", "type": "Literal[\"choice\"]"})


ContentAnswer: TypeAlias = Union["ContentAnswerText", "ContentAnswerLink", "ContentAnswerImage", "ContentAnswerVideo", "ContentAnswerGif", "ContentAnswerVideoNote", "ContentAnswerVoice", "ContentAnswerAudio", "ContentAnswerDocument", "ContentAnswerSticker", "ContentAnswerLocation", "ContentAnswerLiveLocation", "ContentAnswerContacts", "ContentAnswerPoll", "ContentAnswerQuiz", "ContentAnswerEvent", "ContentAnswerList", "ContentAnswerButtons", "ContentAnswerCarousel", "ContentAnswerProduct", "ContentAnswerProducts", "ContentAnswerCatalog", "ContentAnswerOrder", "ContentAnswerBill", "ContentAnswerOrderStatus", "ContentAnswerInvoice", "ContentAnswerPaymentRequest", "ContentAnswerScheduledCall", "ContentAnswerChannelInvite", "ContentAnswerRaw", "ContentAnswerGroupInvite", "ContentAnswerChannelAdminInvite", "ContentAnswerAlbum", "ContentAnswerPhoneRequest", "ContentAnswerLocationRequest", "ContentAnswerTemplate", "ContentAnswerFlow", "ContentAnswerOther", "ContentAnswerUnreadable", "ContentAnswerChoice"]


class Convert(TypedDict):
    file: Media
    to: Fit


class _CopyFlowsRequired(TypedDict):
    from_account: str
    "The account that has them now."


class CopyFlows(_CopyFlowsRequired, total=False):
    names: List[str]
    "The names of the flows. All of them when left out."


class Count(TypedDict):
    count: int
    name: str


class Country(TypedDict):
    "A country, with the two letters that `channels.directory` takes."

    code: str
    name: str


class Counts(TypedDict):
    cancelled: int
    delivered: int
    failed: int
    pending: int
    read: int
    sending: int
    "Given to WhatsApp, no answer yet."
    sent: int
    "Accepted by WhatsApp, also counting the delivered and read ones."
    skipped: int
    "Left out: opted out, or not on WhatsApp."
    total: int


class CreateDevice(TypedDict, total=False):
    id: str | None
    "Your own name for it, such as `shop`. One is made up when you leave it out."
    proxy: str | None
    "Go to WhatsApp through this proxy, such as `socks5://user:password@host:1080`."
    webhook: Wish | None
    "Where to send the events of this device. More webhooks can be added later."


class _CreateKeyRequired(TypedDict):
    name: str
    "What the key is for, so that you know it again."
    permissions: List[Scope]
    "What the key may do. Give each key only what it needs."


class CreateKey(_CreateKeyRequired, total=False):
    addresses: List[str]
    "The only addresses it works from, such as `203.0.113.7` or `10.0.0.0/8`. All when left out."
    devices: List[str]
    "The only devices this key may use. All devices when left out."
    expires_at: int | None
    "Unix time in seconds. The key never expires when left out."
    limits: Limits | None
    "For a script or an AI agent: whom it may write to, how much, when, and whether a person approves each message."
    requests_per_minute: int | None
    "So many requests a minute at most. The next one gets 429 and how long to wait. No limit when left out."


class Current(TypedDict):
    call: LiveCall | None
    "Nothing when this device was in no call since the gateway started."


class _DeliveryRequired(TypedDict):
    attempts: int
    body: Any
    created_at: int
    device: str
    error: str | None
    event: str
    id: int
    next_at: int | None
    "Nothing also while it waits for a webhook that pauses by itself."
    request_id: str
    "Sent along as `X-Webhook-Request-Id`, the same for every attempt."
    state: str
    "`delivered`, `waiting` or `failed`."
    status: int | None
    "The status code of the last answer."
    took_ms: int | None
    url: str
    "Where it was sent, without a password and without what follows a question mark."
    webhook: str


class Delivery(_DeliveryRequired, total=False):
    name: str | None
    "The person or group it is about, when their name is known."
    tries: List[Try] | None
    "The newest 20 tries, newest first. Only there when you ask for this delivery alone."


Destination: TypeAlias = str
"Who gets a message: a phone number with country code, a username such as `@demo`, or the address of a group or channel."


class _DeviceRequired(TypedDict):
    connection: str
    "How its messages travel: `phone` for a linked phone, `cloud` for Meta's official API, `relay` for a program of yours."
    created_at: int
    id: str
    is_business: bool
    "The number uses WhatsApp Business."
    jid: str | None
    lid: str | None
    "WhatsApp's hidden id of this number. Others may mention it by this one."
    name: str | None
    restricted_reason: str | None
    restricted_until: int | None
    state: str
    "`logged_in` when it works, `connecting` while a QR code waits, `stopped` when somebody stopped it, otherwise `disconnected`."
    waiting: int


class Device(_DeviceRequired, total=False):
    about: str | None
    "What people read below the name of this number."
    logged_out_at: int | None
    "When its link with the phone ended, for a number that had one."
    picture_url: str | None
    "The address of its picture. It works for some days."
    tags: List[str]
    "Your own tags for it, from `devices.change_settings`."


class DeviceMetrics(TypedDict):
    "The counters start at zero with the server."

    failed: int
    id: str
    linked: bool
    online: bool
    received: int
    restricted: bool
    "Whether WhatsApp keeps this number from starting new chats."
    sent: int
    stopped: bool
    "Disconnected on purpose, until somebody connects it again."
    unreadable: int
    "Messages that came without their words."
    waiting: int
    "Messages in the queue."


class DeviceResync(TypedDict, total=False):
    "Fetch the chats, contacts, labels and settings of the phone again, when they went out of step."

    only_new: bool
    "Only the changes since the last time, instead of everything."


class DeviceSettings(TypedDict):
    "How one device behaves. Send only the fields that change."

    allow_other_number: bool
    "Let another number take over this device with its chats and history. Without it, WavePost unlinks the other number again, so the chats of two numbers never mix."
    code_template: CodeTemplate | None
    "For a number on the official API: the template at Meta that carries its login codes. Meta takes codes in no other message. It is of the category `AUTHENTICATION`, with a button that copies the code."
    fetch_files_mb: int
    "Fetch each file that arrives at once, when it has at most so many megabytes. 0 leaves it with WhatsApp until somebody opens it, and WhatsApp removes old files."
    fields: Dict[str, Any]
    "Your own notes about this device, such as `{\"branch\": \"Lisbon\", \"customer\": 4711}`. WhatsApp never sees them."
    history_days: int | None
    "How many days of earlier messages the phone hands over when the number is linked, up to 1095. 0 takes none, and left out WhatsApp chooses. It counts the next time the number is linked."
    history_mb: int | None
    "How many megabytes of earlier messages the phone may hand over at most when the number is linked, up to 102400. Left out, WhatsApp chooses. It counts the next time the number is linked."
    icon_on_phone: Icon
    "The picture beside that name. It counts the next time the number is linked. With `history_days` above 90 it is always the one of Windows."
    ignore_channels: bool
    ignore_groups: bool
    "Do not store messages of groups, and send no webhooks for them."
    ignore_statuses: bool
    important_template: ImportantTemplate | None
    "For `important_via` on the official API: a template at Meta with one blank, which takes the whole text. Meta wants one for people who did not write to that number in the last 24 hours."
    important_via: str | None
    "The device that carries the messages marked `important` while WhatsApp restricts this number or its phone is logged out: one on the official API, or one that hands its messages to your program, for SMS for example."
    keep_deleted: bool
    "Keep the words and the file of a message that its writer deletes for everyone. `deleted_at` says that it was deleted."
    keep_per_chat: int | None
    "Keep only so many of the newest messages in each chat. Older ones are removed once an hour. Without a number the settings of the server decide."
    link_previews: bool
    "Show a preview of the first link in every text this number sends, also when the request does not ask for one."
    mark_read: bool
    "Send read receipts for every message that arrives."
    name_on_phone: str | None
    "The name your phone shows for WavePost under Linked devices. It counts the next time the number is linked."
    new_chats_per_day: int | None
    "New chats this device may start per day. When left out it grows with the age of the link: 20 on the first day, no limit after a month. 0 means no limit."
    new_chats_per_minute: int | None
    "New chats this device may start per minute. The server's setting counts when left out. 0 means no limit."
    only_send: bool
    "This number only sends. What people write to it stays on the phone: it is not stored here, not told to your programs and sets off no rule. Receipts still come, and the words that end the blasts still work."
    opt_in_words: List[str]
    "Whoever sends exactly one of these words gets blasts again."
    opt_out_reply: str | None
    "Sent once to a person who opts out."
    opt_out_words: List[str]
    "Whoever sends exactly one of these words gets no more blasts."
    read_on_answer: bool
    "Mark a chat as read when this number writes in it, the way a phone does. People see then that you read them."
    reconnect_tries: int | None
    "How many times in a row WavePost opens a lost connection anew before it leaves the device stopped. 0 stops it at the first cut. Without a number it never gives up."
    refused_files: List[str]
    "Files that are never fetched from WhatsApp, by ending or by type, such as `exe`, `apk` or `application/zip`."
    reject_call_reply: str | None
    "Sent to the caller after a declined call."
    reject_calls: bool
    "Decline every incoming call."
    self_test_hours: int
    "Every so many hours the number sends a message to itself, which deletes itself again. When WhatsApp does not answer it, the connection is opened anew. 0 means never."
    send_hours: HoursAnswer | None
    "The hours in which this number writes to people who did not write in the last 24 hours. Outside of them such a message waits for the next opening. Answers go out at any time, and so does a message with `any_hour`."
    show_online: bool
    "Show this number as online all the time. Its phone stays silent for new messages then."
    tags: List[str]
    "Your own tags, to find and group your devices by, such as `north` or `test`."
    tell_offline_after: int
    "Seconds a number may be away before `device.disconnected` tells your programs. A cut that ends sooner stays quiet. 0 tells every cut at once."


DifyApp: TypeAlias = Union["Literal[\"workflow\", \"completion\"]", "Literal[\"chat\"]"]


class Directory(TypedDict):
    channels: List[Channel]
    next: str | None
    "Pass it as `after` to read on. Nothing on the last page."


class Done(TypedDict):
    "The answer of operations that have nothing to tell besides success."

    ok: bool


class _DossierRequired(TypedDict):
    calls: List[Call]
    contact: Contact | None
    messages: List[Message]
    "Newest first: the chat with this person, and what they wrote in groups."
    opted_out: bool
    "They asked for no more bulk messages."
    reactions: List[Mark]
    votes: List[Mark]


class Dossier(_DossierRequired, total=False):
    "Everything stored about one person."

    next: int | None
    "Give it as `before` for the messages that come next. Missing at the end."


class Ended(TypedDict):
    ended: int
    "How many people get no more of it."


class Entry(TypedDict):
    about: str | None
    "What it was done to: the id of a message, a group, a webhook and so on."
    address: str | None
    "The address it came from."
    at: int
    "Unix seconds."
    device: str | None
    error: str | None
    "The code of the error. Nothing when it went well."
    key: str | None
    "The API key. Nothing for the login of the owner."
    operation: str
    "Such as `messages.send`."
    who: str
    "The name of the key at that time, or `owner`."


class Erased(TypedDict):
    calls: int
    events: int
    "Events, and deliveries to webhooks, that named this person."
    files: int
    messages: int
    reactions: int
    votes: int


class Exit(TypedDict):
    "Where a proxy leaves to the internet."

    address: str
    country: str | None
    "Two letters, such as `ID`."


class _ExportDeviceRequired(TypedDict):
    password: str
    "Seals the file, with 12 characters or more. The file holds the keys of the number, so nobody may open it without this."


class ExportDevice(_ExportDeviceRequired, total=False):
    with_files: bool
    "Take the files of its messages along."


class Extras(TypedDict, total=False):
    "What every kind of message can carry besides its content."

    album: List[Any] | None
    "The album this picture belongs to, and its place in it."
    any_hour: bool
    "It goes out at once, also outside the sending hours of the device."
    audience: List[Address]
    "Who can see a status update."
    by_person: bool
    "A person wrote it, so the bots leave the chat to them."
    code: str | None
    "The login code in its text. On the official API it goes out in a template for codes."
    disappearing_seconds: int | None
    forwarded: bool
    from_channel: FromChannel | None
    "The post of a channel that a forwarded message came from."
    group_status: bool
    "It goes into the status of the group, not into its chat."
    important: bool
    "It goes through the device in `important_via` while this number is restricted or logged out."
    mention_all: bool
    mentions: List[Address]
    origin: Origin | None
    "Where a received message came from."
    reshare: bool
    "Let the people who see a status update share it further."
    secret: str | None
    "Decrypts the votes of a poll and the answers to an event."
    style: Style | None
    typing_seconds: int | None
    "Show \"typing\" for this many seconds before it goes out."
    via: str | None
    "The device that carried it instead of this one."


class Fact(TypedDict):
    about: str
    "Of a number: `connection`, `restriction`, `queue`, `messages`, `new_chats`, `whatsapp_limit`, `answers`, `self_test` or `webhooks`. Of the server: `disk`, `bucket`, `postgres`, `memory`, `numbers`, `faults`, `version`, `update`, `certificate`, `messages` or `webhooks`."
    at: int | None
    "The moment the text speaks of: since when, or until when for a restriction."
    next: str | None
    "What to do about it. Nothing when it is fine."
    state: Mood
    text: str


class _FactsRequired(TypedDict):
    size: int


class Facts(_FactsRequired, total=False):
    animated: bool
    height: int | None
    pages: int | None
    "How many pages a document has."
    seconds: int | None
    sha256: str | None
    "SHA-256 of a received file, in base64."
    thumbnail: str | None
    "A small JPEG in base64."
    waveform: str | None
    "64 steps of loudness in base64."
    width: int | None


class Failed(TypedDict):
    "An update that was tried here and did not come up."

    at: int
    "When the version before took over again."
    version: str


class FileLink(TypedDict):
    until: int
    url: str
    "Put it behind the address of your gateway. Whoever has it can read this one file, and nothing else."


Fit: TypeAlias = Union["Literal[\"image\", \"video\", \"audio\", \"sticker\"]", "Literal[\"gif\"]", "Literal[\"video_note\"]", "Literal[\"voice\"]"]
"What a file is made fit for."


class FlowEndpoint(TypedDict):
    "The data endpoint for the flows of a device."

    address: str
    "Enter this as `endpoint_uri` of a flow. Without `gateway` in cloud.connect it is only the path."
    at_meta: str | None
    "`VALID` when Meta has this key and trusts it. `MISMATCH` when the number was registered again: set the endpoint once more."
    forward_url: str | None
    public_key: str | None
    "The key that Meta seals with."
    secret: str | None
    "Your address can check the header `X-Hub-Signature-256` with this word, like that of a webhook."


class FlowEndpointWish(TypedDict, total=False):
    forward_url: str | None
    "Your address that says which screen comes next. It gets what the person filled in as JSON, and answers with `{\"screen\": \"...\", \"data\": {...}}`. Without it, this only answers Meta's checks."
    private_key: str | None
    "Your own RSA key of 2048 bits or more, as `openssl genpkey` writes it. One is made here when left out, and then it never leaves this server."


class FollowUp(TypedDict):
    "A few messages that go to a person one after the other, until the person answers."

    counts: FollowUpCounts
    created_at: int
    id: str
    name: str
    steps: List[FollowUpStepAnswer]
    "1 to 20 messages, in their order."
    updated_at: int


class FollowUpCounts(TypedDict):
    "How many people stand where."

    answered: int
    completed: int
    "WhatsApp accepted every message and the person has not answered."
    failed: int
    stopped: int
    "Ended by you, or because the person wants no such messages."
    total: int
    waiting: int
    "More messages will go to them."


class _FollowUpPersonRequired(TypedDict):
    chat: str
    ended_at: int | None
    error: str | None
    message_id: str | None
    n: int
    "For the next page: `before`."
    next_at: int | None
    sent: int
    "Messages WhatsApp accepted."
    started_at: int
    status: str
    "`waiting`, `answered`, `completed`, `stopped`, `opted_out` or `failed`."


class FollowUpPerson(_FollowUpPersonRequired, total=False):
    "Where one person stands in a follow-up."

    name: str | None
    "Their name, when it is known."


class FollowUpStarted(TypedDict):
    already: int
    "Were in the middle of it already. Nothing changed for them."
    errors: List[RowError]
    "Why it could not start for somebody, at most 100 of them."
    opted_out: int
    started: int


class FollowUpStep(TypedDict):
    after_seconds: int
    "Seconds after the message before it, or after the start. 86400 is a day."
    content: Content
    "What to send. `{{name}}` becomes the value of the person."


class FollowUpStepAnswer(TypedDict):
    after_seconds: int
    "Seconds after the message before it, or after the start. 86400 is a day."
    content: ContentAnswer
    "What to send. `{{name}}` becomes the value of the person."


class Follower(TypedDict):
    id: str
    name: str | None
    role: str | None


Font: TypeAlias = Literal["system", "bold", "script", "handwritten", "serif", "heavy", "typewriter"]


Form: TypeAlias = Union["Literal[\"wavepost\", \"evolution_api\", \"waha\", \"openwa\"]", "Literal[\"wuzapi\"]", "Literal[\"wuzapi_json\"]", "Literal[\"google_sheets\"]"]
"The form of the events of a webhook."


class Found(TypedDict):
    messages: List[Message]
    names: Dict[str, str]
    "The names that are known of the chats and senders in this answer."
    next_before: int | None
    total: int | None
    "Only when you asked to count."


class Found2(TypedDict):
    found: bool
    id: str | None
    is_business: bool
    needs_key: bool
    "This username is protected: ask its owner for the key and send it as `key`."
    phone: str | None


class FromChannel(TypedDict):
    channel: str
    name: str
    server_id: int


GraphVerb: TypeAlias = Literal["GET", "POST", "DELETE"]


class _GroupRequired(TypedDict):
    community: str | None
    "The community this group belongs to."
    created_at: int | None
    description: str | None
    id: str
    is_community: bool
    name: str | None
    owner: str | None
    participant_count: int | None
    settings: GroupState | None


class Group(_GroupRequired, total=False):
    can_write: bool | None
    "Whether this number may write in the group."
    creator_country: str | None
    "The country of the phone number that made the group."
    described_at: int | None
    hides_numbers: bool
    "People are named by WhatsApp's hidden ids instead of phone numbers."
    incomplete: bool
    "You asked for the details, and WhatsApp did not give them for this group."
    is_announcement_group: bool
    "The announcement group of its community."
    named_at: int | None
    "The rest is known only when you ask for one group, or for the details of all."
    not_added: List[Change]
    "Only for a new group: the people who are not in it, and why."
    participants: List[Participant]
    "Left out in lists, unless you ask for the details."
    picture_url: str | None
    "Only behind an invite link: the address of the picture."
    role: str | None
    "What this number is in the group: `member`, `admin` or `owner`."
    settings_error: str | None
    "Only for a new group: why a setting you asked for is not on."
    suspended: bool
    "WhatsApp closed this group."


class _GroupCreateRequired(TypedDict):
    name: str
    "The name of the group."


class GroupCreate(_GroupCreateRequired, total=False):
    "Create a group. Whoever could not be added is named in `not_added`."

    community: Address | None
    "Put the new group in this community."
    description: str | None
    "The words under the name of the group. Empty takes them away."
    disappearing_seconds: int | None
    "Messages disappear after this many seconds: 86400, 604800 or 7776000."
    participants: List[Address]
    "The people to begin with. This number is in it by itself."
    settings: GroupWishes
    "The settings to begin with."


class GroupJoin(TypedDict):
    "Join a group with an invite link."

    invite: str
    "The link of the group, or the code at its end."


class GroupJoinPrivate(TypedDict):
    "Join a group with a private invitation that an admin sent to this number."

    admin: Address
    code: str
    "The code of the invitation, from the message with it."
    expires_at: int
    "When the invitation ends, from the message with it."
    group: Address


class _GroupStateRequired(TypedDict):
    approve_members: bool
    disappearing_seconds: int | None
    members_can_add: bool | None
    only_admins_edit: bool
    only_admins_send: bool


class GroupState(_GroupStateRequired, total=False):
    members_can_share_link: bool | None


class GroupStats(TypedDict):
    "Who writes in a group, and who never does."

    from_former: int
    "Messages of people who have left the group."
    id: str
    members: List[MemberStats]
    "Everybody in the group now, the one who writes most first."
    name: str | None
    silent: int
    "Those of them without a message in this time."
    since: int


class GroupWishes(TypedDict, total=False):
    "The settings of a group that is about to be made. What you leave out stays as WhatsApp has it."

    approve_members: bool | None
    members_can_add: bool | None
    members_can_share_link: bool | None
    only_admins_edit: bool | None
    only_admins_send: bool | None
    share_history: bool | None
    "New members can read earlier messages."


class History(TypedDict, total=False):
    "What to bring over."

    days: int | None
    "1 to 365, 3 when left out."
    skip_files: bool
    "Leave pictures, videos, sounds and documents out. Their names are written instead."
    skip_groups: bool
    "Groups stay out of Chatwoot."
    timezone: str | None
    "Whose clock tells the days apart, such as `Europe/London`. UTC when left out."


class Hits(TypedDict):
    messages: List[Message]
    "Newest first."
    names: Dict[str, str]
    "The names that are known of the chats and senders in this answer."
    next_before: int | None


_HoursRequired = TypedDict("_HoursRequired", {"from": "str", "timezone": "str", "until": "str"})


class Hours(_HoursRequired, total=False):
    "Opening hours on the clock of a place."

    days: List[int]
    "0 or 7 is Sunday, 6 is Saturday. Every day when left out."
    outside: bool
    "Turns it around: every time but these hours. For an away message."


HoursAnswer = TypedDict("HoursAnswer", {"days": "List[int]", "from": "str", "outside": "bool", "timezone": "str", "until": "str"})


Icon: TypeAlias = Union["Literal[\"chrome\", \"firefox\", \"safari\", \"edge\", \"opera\"]", "Literal[\"mac\"]", "Literal[\"windows\"]"]
"What a phone shows beside a linked device."


class _ImportDeviceRequired(TypedDict):
    file: str
    "The id of the file, from `media.upload`."
    password: str
    "The password it was sealed with."


class ImportDevice(_ImportDeviceRequired, total=False):
    id: str | None
    "Another id for the device. It keeps its own when left out."
    start: bool
    "Connect at once. Send `false` while the number still runs in its old place: WhatsApp allows it in one at a time."


class ImportantTemplate(TypedDict):
    "A template at Meta that holds a whole message in its one blank."

    language: str
    "The language of the template as Meta writes it, such as `en` or `pt_BR`."
    name: str


class Incident(TypedDict):
    at: int
    ends_at: str | None
    "When WhatsApp wanted to end it."
    held_back: bool
    "Whether it began. `false` when it was over."
    reason: str | None


class _IncomingRequired(TypedDict):
    content: ContentAnswer
    "The message, with places in any of its texts."
    created_at: int
    device: str
    has_secret: bool
    id: str
    important: bool
    "It cannot wait, such as a login code: it goes out at night too, and another way while the number is restricted."
    last: LastCall | None
    "How the newest call went."
    name: str | None
    "What you call it in lists."
    once_by: str | None
    "What tells one call from another, such as `{{id}}`. The same value sends once, as long as its message is kept."
    only_when: Dict[str, str]
    "Sends only when each of these fields has this value, such as `{\"status\": \"paid\"}`."
    secret: str | None
    "Refuses every call that is not signed with it: HMAC-SHA256 of the body, in hex or base64. A secret that starts with `whsec_` or `v1,whsec_` needs no header, because Supabase, Clerk and others all sign the same way with it."
    signature_header: str | None
    "The header with the signature, such as `X-Shopify-Hmac-Sha256`, `X-WC-Webhook-Signature` or `X-Hub-Signature-256`."
    to: str
    "Who gets the message: a phone number, a group, or a place such as `{{customer.phone}}`. A place gives a phone number with its country code, and never a group."


class Incoming(_IncomingRequired, total=False):
    "What becomes of a call. The places are the names of its fields, such as `{{customer.phone}}` or `{{items.0.name}}`."

    calls: List[IncomingCall] | None
    "The newest 10 calls, the newest first. Only when you read one incoming webhook."
    path: str | None
    "Put the address of your gateway in front of it. Told only once, when it is made."


class IncomingCall(TypedDict):
    "A call that is kept, so that you see why it did not fit."

    at: int
    error: str | None
    "The code of the error, or the places that got no value."
    fields: Dict[str, str]
    "The fields it brought. A long value is cut at 80 characters."
    missing: List[str]
    "The places of the message that got no value."
    more: int
    "How many more fields it brought than are kept."
    state: str
    "`sent`, `skipped` or `failed`."
    test: bool
    "Made with `incoming.test`."


class IncomingTried(TypedDict):
    message: str | None
    "The id of the message, or nothing when `only_when` does not fit."


class _IncomingWishRequired(TypedDict):
    content: Content
    "The message, with places in any of its texts."
    to: str
    "Who gets the message: a phone number, a group, or a place such as `{{customer.phone}}`. A place gives a phone number with its country code, and never a group."


class IncomingWish(_IncomingWishRequired, total=False):
    "What becomes of a call. The places are the names of its fields, such as `{{customer.phone}}` or `{{items.0.name}}`."

    important: bool
    "It cannot wait, such as a login code: it goes out at night too, and another way while the number is restricted."
    name: str | None
    "What you call it in lists."
    once_by: str | None
    "What tells one call from another, such as `{{id}}`. The same value sends once, as long as its message is kept."
    only_when: Dict[str, str]
    "Sends only when each of these fields has this value, such as `{\"status\": \"paid\"}`."
    secret: str | None
    "Refuses every call that is not signed with it: HMAC-SHA256 of the body, in hex or base64. A secret that starts with `whsec_` or `v1,whsec_` needs no header, because Supabase, Clerk and others all sign the same way with it."
    signature_header: str | None
    "The header with the signature, such as `X-Shopify-Hmac-Sha256`, `X-WC-Webhook-Signature` or `X-Hub-Signature-256`."


InstallPlugin = TypedDict("InstallPlugin", {"device": "str | None", "from": "str | None", "permissions": "List[Scope] | None", "settings": "Dict[str, Any]", "source": "str | None"}, total=False)


class Invite(TypedDict):
    link: str


class JoinRequest(TypedDict):
    id: str
    requested_at: int | None


class Joined(TypedDict):
    group: str
    waiting: bool
    "True when an admin has to approve first."


class _KeyRequired(TypedDict):
    created_at: int
    devices: List[str]
    "The only devices this key may use. `shop-*` stands for all whose id begins so. Empty means all."
    expires_at: int | None
    id: str
    limits: LimitsAnswer | None
    "What it may send, for a key that may not send everything."
    name: str
    permissions: List[Scope]


class Key(_KeyRequired, total=False):
    addresses: List[str]
    "The only addresses it works from, such as `203.0.113.7` or `10.0.0.0/8`. Empty means all."
    last_used_at: int | None
    requests_per_minute: int | None
    "So many requests a minute at most. The next one gets 429 and how long to wait."


Kind: TypeAlias = Union["Literal[\"text\", \"number\", \"yes_no\"]", "Literal[\"secret\"]", "Literal[\"choice\"]", "Literal[\"zone\"]", "Literal[\"days\"]", "Literal[\"dates\"]", "Literal[\"time\"]", "Literal[\"group\"]", "Literal[\"url\"]"]


class Label(TypedDict):
    chats: List[str]
    color: int | None
    id: str
    kind: str
    "`custom` for your own ones. `predefined`, `favorites`, `groups`, `unread` and `other` come from WhatsApp."
    name: str
    order: int | None
    "Its place in the list on the phone."


Language: TypeAlias = Union["Literal[\"en\"]", "Literal[\"id\"]", "Literal[\"pt\"]", "Literal[\"es\"]"]


class Last(TypedDict):
    at: int
    error: str | None
    state: str
    "`delivered`, `waiting` or `failed`."
    status: int | None


class LastCall(TypedDict):
    "Nothing of what was sent, because that is about a person."

    at: int
    error: str | None
    "The code of the error, or the places that got no value."
    state: str
    "`sent`, `skipped` or `failed`."


class Limits(TypedDict, total=False):
    approval: bool
    "Each message waits until a person approves it."
    hours: Hours | None
    "The only hours in which it may send."
    messages_per_day: int | None
    "At most this many messages in 24 hours."
    only_to: List[Address]
    "The only people and groups this key may write to. Everyone when left out."


class LimitsAnswer(TypedDict):
    approval: bool
    "Each message waits until a person approves it."
    hours: HoursAnswer | None
    "The only hours in which it may send."
    messages_per_day: int | None
    "At most this many messages in 24 hours."
    only_to: List[Address]
    "The only people and groups this key may write to. Everyone when left out."


class Line(TypedDict):
    at: int
    "Unix seconds."
    level: str
    "`warn` or `error`."
    text: str
    times: int
    "How often it came in a row."


class Link(TypedDict):
    link: str


class _LinkPageRequired(TypedDict):
    created_at: int
    device: str
    expires_at: int
    linked_at: int | None
    "When a number was linked with it. The link is used up then."
    name: str | None
    tries_left: int


class LinkPage(_LinkPageRequired, total=False):
    path: str | None
    "Put the address of your gateway in front of it. Told only once, when the link is made."


class Linked(TypedDict):
    "Which groups were linked or unlinked."

    failed: List[str]
    groups: List[str]


class LinkedDevice(TypedDict):
    "A phone, a computer or a program that uses this number."

    number: int
    "0 is the phone. WhatsApp counts the others up and never uses a number again."
    phone: bool
    this: bool
    "This gateway."


class _ListRowRequired(TypedDict):
    id: str
    "Comes back in the webhook when someone picks this row."
    title: str


class ListRow(_ListRowRequired, total=False):
    description: str | None


class _ListSectionRequired(TypedDict):
    rows: List[ListRow]


class ListSection(_ListSectionRequired, total=False):
    title: str


class ListSectionAnswer(TypedDict):
    rows: List[ListRow]
    title: str


class Listed(TypedDict):
    "A proxy of the shared list and who goes through it."

    added_at: int | None
    address: str
    "Without its name and password."
    devices: List[str]
    from_environment: bool
    "It stands in `WAVEPOST_PROXY`, so only a restart with other settings takes it away."
    id: str
    most: int | None
    "So many numbers go through it at most. When every proxy is full, the numbers that are left go through the emptiest one all the same, and never without a proxy."


class Listen(TypedDict, total=False):
    "Turns voice messages into text before the bot gets them."

    key: str | None
    "Never shown again. Left out, the key of the bot counts when both are the same server."
    language: str | None
    "Such as `id`. Found by itself when left out."
    model: str | None
    "`whisper-1` when left out."
    url: str | None
    "A server with `/audio/transcriptions`, such as OpenAI, Groq or your own Whisper. `https://api.openai.com/v1` when left out."


class ListenAnswer(TypedDict):
    "Turns voice messages into text before the bot gets them."

    key: str | None
    "Never shown again. Left out, the key of the bot counts when both are the same server."
    language: str | None
    "Such as `id`. Found by itself when left out."
    model: str | None
    "`whisper-1` when left out."
    url: str | None
    "A server with `/audio/transcriptions`, such as OpenAI, Groq or your own Whisper. `https://api.openai.com/v1` when left out."


class _LiveCallRequired(TypedDict):
    answered_at: int | None
    direction: str
    "`incoming` or `outgoing`."
    ended_at: int | None
    id: str
    muted: bool
    peer: str
    peer_muted: bool
    "The other side muted their microphone."
    playing: bool
    "A file is playing."
    reason: str | None
    "Why it ended: `hung_up`, `peer_hung_up`, `declined`, `no_answer`, `no_media`, `file_ended`, `socket_closed` or `failed`."
    received_frames: int
    "Frames of 60 ms that arrived."
    received_pictures: int
    recording: bool
    recording_id: str | None
    "The finished recording, a stored file."
    sound_heard: bool
    "Something louder than silence was heard in either direction."
    started_at: int
    state: State
    video: bool


class LiveCall(_LiveCallRequired, total=False):
    "The call a device is in, or the last one it was in."

    audio_token: str | None
    "Opens the sound socket once, for clients that cannot send an API key. Only in the answer that starts the call."
    video_token: str | None


class LiveChannel(TypedDict):
    channel: str
    error: str | None
    "Why WhatsApp refused the last time."
    renewed_at: int | None
    "When WhatsApp last agreed. Nothing before the first time."
    renews_at: int
    "When this server asks again."
    since: int


class Mark(TypedDict):
    "A reaction or a vote."

    at: int
    message: str
    value: str
    "The emoji, or the chosen options."


Match: TypeAlias = Union["Literal[\"starts_with\"]", "Literal[\"contains\"]", "Literal[\"exact\"]", "Literal[\"pattern\"]"]


class MediaFields(TypedDict, total=False):
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


Media: TypeAlias = Union["MediaFields", "Path", "bytes"]


class MediaAnswer(TypedDict, total=False):
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."

    base64: str | None
    facts: Facts | None
    "What the gateway found out about the file."
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class MemberStats(TypedDict):
    id: str
    last_at: int | None
    "Their newest message here, also from before that time. Empty when WavePost has none."
    messages: int
    "Messages in this time."
    name: str | None
    phone: str | None
    role: str
    "`member`, `admin` or `owner`."


class _MessageRequired(TypedDict):
    chat: str
    content: ContentAnswer | None
    "Everything in the message, in the shape the send operations take."
    created_at: int
    device_id: str
    error: str | None
    error_code: str | None
    from_me: bool
    id: str
    kind: str
    "The type of `content`, such as `text`, `image` or `poll`."
    reply_to: str | None
    sender: str | None
    state: str
    "`queued`, `sending`, `accepted`, `delivered`, `read` or `failed`."
    text: str | None
    "The text, the caption or the question."
    updated_at: int


class Message(_MessageRequired, total=False):
    audience: int | None
    "For a status: how many people it was sent to."
    chat_lid: str | None
    "WhatsApp's hidden id of the person in this chat, when it is known. Only on one message at a time."
    deleted_at: int | None
    "Set when it was deleted for everyone. Its content is gone then."
    edited_at: int | None
    mentions: List[Address]
    metadata: Any
    "Your own data from the request that sent it."
    origin: Origin | None
    "For a received message: the ad, the album or the message it came from."
    parts: List[str]
    "The messages of an album."
    reactions: List[Reaction]
    "Who reacted to it, and with what."
    send_at: int | None
    via: str | None
    "The device that carried it, when it went another way than through this number."
    written_on: str | None
    "What it was written on, as far as its id tells: `android`, `iphone`, `web` or `desktop`."


class _MetricsRequired(TypedDict):
    devices: List[DeviceMetrics]
    faults: int
    "Faults in WavePost since the start. The log names the place of each."
    requests: RequestMetrics
    started_at: int
    system: SystemMetrics
    uptime_seconds: int
    version: str
    webhooks: WebhookMetrics


class Metrics(_MetricsRequired, total=False):
    bucket: BucketMetrics | None
    "Only when files are kept in a bucket."
    mysql: MirrorMetrics | None
    "Only when a copy goes to MySQL or MariaDB."
    postgres: MirrorMetrics | None
    "Only when a copy goes to PostgreSQL."


class _MirrorMetricsRequired(TypedDict):
    waiting: int
    "Changed rows that are not in the copy yet."


class MirrorMetrics(_MirrorMetricsRequired, total=False):
    error: str | None
    "Why the last attempt failed. Missing while all is well."


Mood: TypeAlias = Union["Literal[\"good\"]", "Literal[\"attention\"]", "Literal[\"stopped\"]"]


class _NewBlastRequired(TypedDict):
    content: Content
    "Every text in it may hold places such as `{{name}}`. `{{phone}}` always works."
    name: str
    "What you call the blast in lists."


class NewBlast(_NewBlastRequired, total=False):
    check_numbers: bool
    "Leave out numbers that are not on WhatsApp instead of trying them."
    csv: str | None
    "A table with a header line. The column `phone` is needed, every other column fills the place of its name."
    follow_up: str | None
    "The follow-up that starts for each person who got the message. Its first wait begins then."
    interval_seconds: int | None
    "The pause between two people, 1 to 86400. 5 when left out. Some variation is added."
    labels: List[str]
    "Everyone in the chats with one of these labels, by id or name, beside the people named here. `{{name}}` is the name you know them by."
    recipients: List[Person]
    "The people, or use `csv`."
    sheet: SheetTab | None
    "Or a tab of a Google Sheet that is connected with a webhook. It is read once, now."
    skip_blasts: List[str]
    "Ids of earlier blasts. Whoever got one of them, or is still in its line, is left out of this one."
    starts_at: int | None
    "Unix time in seconds. Starts now when left out."


class NewChatDay(TypedDict):
    answered: int
    day: str
    "Such as `2026-12-27`."
    started: int


class NewChatLimit(TypedDict):
    "How WhatsApp itself limits the new chats of a number. Chats that exist are never part of it."

    allowed: int | None
    "New chats allowed until `renews_at`."
    counted: bool
    "WhatsApp counts the new chats of this number. Many numbers have no such limit."
    held_back: bool
    "WhatsApp refuses new chats of this number right now."
    held_back_reason: str | None
    "The word WhatsApp uses for the reason."
    held_back_until: int | None
    left: int | None
    renews_at: int | None
    used: int | None
    warning: NewChatWarning | None
    "How far WhatsApp went with its warnings."


NewChatWarning: TypeAlias = Literal["first", "second", "used_up"]


class NewChats(TypedDict):
    "The people a number wrote to first, which is what WhatsApp watches."

    allowed_per_day: int | None
    "The most that WavePost allows in 24 hours now. Nothing means no limit."
    allowed_per_minute: int | None
    days: List[NewChatDay]
    "Each day in UTC, the newest first. Days without any are left out."
    incidents: List[Incident]
    "When WhatsApp held new chats back, or let them through again, the newest first."
    unanswered_today: int
    "In the last 24 hours, without an answer so far."


class _NewCloudTemplateRequired(TypedDict):
    category: str
    "`MARKETING`, `UTILITY` or `AUTHENTICATION`."
    components: List[Any]
    "Its parts, in Meta's own form: `[{\"type\": \"BODY\", \"text\": \"Hi {{1}}\", \"example\": {\"body_text\": [[\"Ben\"]]}}]`."
    language: str
    "Such as `id` or `en_US`."
    name: str
    "Small letters, digits and `_`."


class NewCloudTemplate(_NewCloudTemplateRequired, total=False):
    allow_category_change: bool
    "Let Meta put it into another category in place of refusing it."
    parameter_format: str | None
    "`NAMED` when the fields have names, such as `{{order}}`. Numbers, such as `{{1}}`, when left out."


class _NewCodeRequired(TypedDict):
    text: str
    "What stands in the chat before the person sends it."


class NewCode(_NewCodeRequired, total=False):
    picture: str | None
    "Also give a picture: `PNG` or `SVG`. `PNG` when left out."


class NewFile(TypedDict):
    file: Media


class _NewFlowRequired(TypedDict):
    categories: List[str]
    "Such as `SIGN_UP`, `APPOINTMENT_BOOKING`, `CONTACT_US`, `SURVEY` or `OTHER`."
    name: str
    "What you call the flow. Customers do not see it."


class NewFlow(_NewFlowRequired, total=False):
    copy_of: str | None
    "Begin with a copy of this flow."
    endpoint_uri: str | None
    "Where phones ask for the next screen. `cloud.flow_endpoint` shows the address of WavePost for it."
    json: Any
    "Its screens, in Meta's Flow JSON. They can come later, with `cloud.set_flow_json`."
    publish: bool
    "Publish it at once. Its screens have to be free of errors for that."


class NewFollowUp(TypedDict):
    "A few messages that go to a person one after the other, until the person answers."

    name: str
    "What you call the follow-up in lists."
    steps: List[FollowUpStep]
    "1 to 20 messages, in their order."


class NewId(TypedDict):
    id: str


class _NewKeyRequired(TypedDict):
    created_at: int
    devices: List[str]
    "The only devices this key may use. `shop-*` stands for all whose id begins so. Empty means all."
    expires_at: int | None
    id: str
    limits: LimitsAnswer | None
    "What it may send, for a key that may not send everything."
    name: str
    permissions: List[Scope]
    secret: str
    "Shown once. Only a hash is stored."


class NewKey(_NewKeyRequired, total=False):
    addresses: List[str]
    "The only addresses it works from, such as `203.0.113.7` or `10.0.0.0/8`. Empty means all."
    last_used_at: int | None
    requests_per_minute: int | None
    "So many requests a minute at most. The next one gets 429 and how long to wait."


class NewLinkPage(TypedDict, total=False):
    hours: int | None
    "How long the link works, from 1 to 168 hours. 24 when you leave it out."
    name: str | None
    "Who asks for the number, such as the name of your company. The page shows it."
    tries: int | None
    "How many times somebody may ask for codes, from 1 to 20. 5 when you leave it out."


class _NewLoginCodeRequired(TypedDict):
    to: Address
    "The phone number with its country code."


class NewLoginCode(_NewLoginCodeRequired, total=False):
    "A login code to send. WavePost makes the code itself."

    app: str | None
    "The name of your app, for the text."
    digits: int | None
    "How many digits, 4 to 8. 6 when left out."
    minutes: int | None
    "How long it works, 1 to 60 minutes. 5 when left out."
    text: str | None
    "Your own text, in any language, with `{{code}}` in it. `{{app}}` and `{{minutes}}` are filled in too. From a number on the official API people get the words of Meta's template in its place."


class _NewOpeningRequired(TypedDict):
    day: str
    "`mon` to `sun`."
    mode: str
    "`specific_hours`, `open_24h` or `appointment_only`."


class NewOpening(_NewOpeningRequired, total=False):
    "One time a business is open, as it is asked for."

    closes: int | None
    "Minutes after midnight. Only for `specific_hours`."
    opens: int | None
    "Minutes after midnight. Only for `specific_hours`."


class _NodeRequired(TypedDict):
    tag: str
    "Such as `iq` or `presence`."


class Node(_NodeRequired, total=False):
    "A piece of WhatsApp's own protocol."

    attrs: Dict[str, str]
    base64: str | None
    "Bytes inside as base64, in place of pieces."
    children: List[Node]
    "The pieces inside."
    text: str | None
    "A text inside, in place of pieces."


class NodeAnswer(TypedDict):
    answer: Node | None
    "What WhatsApp answered, for an `iq`."
    id: str | None
    "The id it was sent with."


class Nudge(TypedDict, total=False):
    "What happens when the person does not answer."

    after_minutes: int
    tell_bot: str | None
    "Given to the bot as if the person had written it, so that a flow goes on."
    text: str | None
    "Sent to the person."


class NudgeAnswer(TypedDict):
    "What happens when the person does not answer."

    after_minutes: int
    tell_bot: str | None
    "Given to the bot as if the person had written it, so that a flow goes on."
    text: str | None
    "Sent to the person."


class _OfferRequired(TypedDict):
    service: Service
    "A service of the type `openai`. Its `model` may be left out."


class Offer(_OfferRequired, total=False):
    bot: str | None
    "Use the saved key of this bot, when you leave the key out."


class OnChat(TypedDict):
    "A label as it stands next to a chat."

    color: int | None
    id: str
    name: str


OpenaiApi: TypeAlias = Union["Literal[\"chat\"]", "Literal[\"responses\"]"]


class Opening(TypedDict):
    closes: int | None
    day: str
    "`mon` to `sun`."
    mode: str
    "`specific_hours`, `open_24h` or `appointment_only`."
    opens: int | None
    "Minutes after midnight."


class OptOut(TypedDict):
    at: int
    chat: str
    source: str
    "`message` when the person asked for it, `api` when you set it."


class Order(TypedDict):
    created_at: int | None
    lines: List[OrderLine]
    subtotal: Price | None
    total: Price | None


class OrderLine(TypedDict):
    id: str | None
    name: str | None
    price: Price | None
    quantity: int | None


OrderStep: TypeAlias = Literal["pending", "processing", "partially_shipped", "shipped", "completed", "canceled"]
"How far an order is."


class Origin(TypedDict, total=False):
    "Where a received message came from and what it belongs to. The names are those of GOWA's webhooks."

    album: AlbumSize | None
    "How many pictures and videos follow, on the message that opens an album."
    album_id: str | None
    "The message that opened the album this picture is in."
    complete: bool | None
    "On an answer of Meta AI, which grows while it is written: `false` while more words follow, `true` when it is whole."
    conversion: Dict[str, Any]
    "The way into the chat, such as `entry_point_conversion_source` and `entry_point_conversion_app`."
    expiration: int | None
    "Seconds until it disappears."
    forwarded: bool
    forwarding_score: int | None
    "How many times it was forwarded."
    group_status: bool
    "It was posted in the status of the group, not written in its chat."
    motion_of: str | None
    "The picture that this short video belongs to: a live or motion photo comes as two messages."
    quoted_body: str | None
    "The text it answers."
    quoted_type: str | None
    "What kind of message the answered one was, such as `image`. A picture without words has nothing else to show."
    referral: Dict[str, Any]
    "The Meta ad that started the chat: `ctwa_clid`, `source_id`, `source_url`, `source_app`, `ad_title`, `ad_body` and more."
    replied_to_sender: str | None
    replied_to_status: bool
    "It answers a status, not a message in the chat."
    server_id: int | None
    "The number of a post in a channel. Its file, its counts and the posts before it are asked for with it."


class _OwnBucketRequired(TypedDict):
    bucket: str | None
    endpoint: str | None
    files: int
    "How many files went there so far."
    key_id: str | None
    prefix: str | None
    region: str | None
    since: int | None
    "Files of messages since this moment are copied."


class OwnBucket(_OwnBucketRequired, total=False):
    "The bucket of a device, without its secret."

    error: str | None
    "Why the last copy failed. Missing while all is well."


class Page(TypedDict):
    entries: List[Entry]
    "Newest first."
    next_before: int | None


class PairCode(TypedDict):
    code: str
    "Type it on the phone under Linked devices, Link with phone number."


class _ParticipantRequired(TypedDict):
    id: str
    lid: str | None
    phone: str | None
    role: str
    "`member`, `admin` or `owner`."
    username: str | None


class Participant(_ParticipantRequired, total=False):
    label: str | None
    "The label that stands next to this person in the group."


class PasskeyAnswer(TypedDict):
    "What `navigator.credentials.get()` gave, with its bytes in base64url."

    id: str
    "The id of the message, from the answer to sending it or from an event."
    rawId: str
    "As the browser gives it."
    response: PasskeyProof
    "As the browser gives it."
    type: str
    "As the browser gives it: `public-key`."


class _PasskeyProofRequired(TypedDict):
    authenticatorData: str
    clientDataJSON: str
    signature: str


class PasskeyProof(_PasskeyProofRequired, total=False):
    userHandle: str | None


class PasskeyStep(TypedDict):
    "Where linking with a passkey stands."

    challenge: Any
    "The options for `navigator.credentials.get()` in the browser, on a page of web.whatsapp.com."
    code: str | None
    "Compare it with the phone."
    error: str | None
    "Why the last try failed."
    skip_code: bool
    "True when WhatsApp needs no comparison."
    status: str
    "`none`, `awaiting_response` or `awaiting_confirmation`."


class Pause(TypedDict):
    error: str
    "What went wrong the last time."
    next_at: int
    "When it is tried again."
    since: int


class PayPix(TypedDict):
    "A Pix key. The person writes the amount."

    key: str
    key_type: PixKind
    name: str
    "Who gets the money, as people see it."
    type: Literal["pix"]


class PayPixCode(TypedDict):
    "A Pix code that holds the amount, made by your bank."

    code: str
    key: str
    key_type: PixKind
    name: str
    type: Literal["pix_code"]


class PayLink(TypedDict):
    "A web page where people pay."

    type: Literal["link"]
    url: str


class PayBoleto(TypedDict):
    "The number of a Brazilian boleto."

    number: str
    type: Literal["boleto"]


class PayOther(TypedDict):
    "Any other way, in WhatsApp's own form of `payment_settings`, such as a payment gateway in India."

    settings: Any
    type: Literal["other"]


Pay: TypeAlias = Union["PayPix", "PayPixCode", "PayLink", "PayBoleto", "PayOther"]
"One way to pay a bill."


class Period(TypedDict):
    at: int
    "When it began, in Unix seconds."
    received: int
    sent: int


class _PersonRequired(TypedDict):
    to: str


class Person(_PersonRequired, total=False):
    variables: Dict[str, str]
    "Values for the places in the message, such as `{\"name\": \"Ana\"}`."


class _PersonAnswerRequired(TypedDict):
    about: str | None
    business_name: str | None
    device_numbers: List[int]
    "The numbers of the linked devices. 0 is the phone."
    devices: int
    "How many devices this account uses."
    id: str
    is_business: bool
    lid: str | None
    phone: str | None
    picture_id: str | None
    username: str | None


class PersonAnswer(_PersonAnswerRequired, total=False):
    verified_level: str | None
    "How far WhatsApp vouches for the name of a business: `high` or `low`. Nothing when it does not say."


class Phone(TypedDict):
    phone: str
    "The number to link, with country code."


class _PictureRequired(TypedDict):
    id: str | None
    url: str | None
    "Nothing when there is no picture, or when privacy settings hide it. `reason` says which of the two."


class Picture(_PictureRequired, total=False):
    reason: str | None
    "Why there is no address: `none` or `hidden`."


class Pin(TypedDict):
    pin: str
    "6 digits. Meta asks for them whenever this number is registered again."


PixKind: TypeAlias = Union["Literal[\"cpf\", \"cnpj\", \"email\", \"phone\"]", "Literal[\"random\"]"]
"What a Pix key is."


class _PlaceRequired(TypedDict):
    latitude: float
    longitude: float


class Place(_PlaceRequired, total=False):
    address: str | None
    name: str | None


class _PlanRequired(TypedDict):
    first_at: int
    "The first time, in Unix seconds."
    to: Destination


class Plan(_PlanRequired, total=False):
    "What to send and when."

    bot: Begin | None
    "A bot begins a conversation at that time, in place of a message."
    content: Content | None
    "What to send. Leave it out when a bot begins instead."
    day_of_month: int | None
    "For a monthly repeat, 1 to 31. A shorter month uses its last day."
    ends_at: int | None
    "No more after this moment, in Unix seconds."
    extras: Extras
    most: int | None
    "Stop after this many messages."
    name: str | None
    "Your own name for it."
    repeat: Repeat
    "How often it goes out again. Without it, once."
    timezone: str | None
    "The clock the repeats follow, such as `Europe/London`. Summer time is taken into account. UTC when left out."
    weekdays: List[int]
    "For a weekly repeat: 0 or 7 is Sunday, 6 is Saturday. The day of `first_at` when left out."


class Plugin(TypedDict):
    "What a plugin says about itself."

    about: str
    created_at: int
    device: str | None
    "The only device it hears and uses. Nothing for all of them."
    events: List[str]
    "The events it hears, with `message.*` for a group of them."
    fields: List[PluginField]
    id: str
    last_error: str | None
    "Why its last run failed. Nothing once a run ends well again, or after its settings changed."
    last_error_at: int | None
    last_sent_at: int | None
    name: str
    paused: bool
    paused_because: str | None
    "Why WavePost paused it. Nothing when you did."
    permissions: List[Scope]
    "What it may do."
    secrets: List[str]
    "The secrets that are filled in, by name."
    sent: int
    "How many messages it has sent since it was installed."
    settings: Dict[str, Any]
    "Without the secrets."
    sha256: str
    "Of its source."
    updated_at: int
    version: str
    waits_for: List[str]
    "The settings that have to be filled in before it does anything."


class PluginField(TypedDict):
    "One setting of a plugin."

    about: str | None
    choices: List[str]
    kind: Kind
    label: str
    must: bool
    "The plugin does nothing before this is filled in."
    name: str


class PluginHead(TypedDict):
    "What a plugin says about itself."

    about: str
    events: List[str]
    "The events it hears, with `message.*` for a group of them."
    fields: List[PluginField]
    id: str
    name: str
    version: str


class PluginLine(TypedDict):
    at: int
    text: str


class PluginLog(TypedDict):
    "Since the start of WavePost."

    dropped: int
    "Events it never heard, because 200 others were already waiting for it."
    lines: List[PluginLine]
    "The last 50 lines, the oldest first."


Presence: TypeAlias = Literal["online", "offline"]


class Preview(TypedDict):
    "What a blast would do, without sending anything."

    errors: List[RowError]
    "At most 100."
    estimated_seconds: int
    had_earlier: int
    "Left out because of `skip_blasts`."
    invalid: int
    opted_out: int
    samples: List[Sample]
    "The first three messages as the people would get them."
    total: int
    valid: int
    variables: List[str]


class Price(TypedDict):
    amount_1000: int
    "In thousandths: 12500 is 12.5."
    currency: str | None


class _PrivacyRequired(TypedDict):
    about: PrivacyValue | None
    calls: PrivacyValue | None
    defense: PrivacyValue | None
    group_add: PrivacyValue | None
    last_seen: PrivacyValue | None
    messages: PrivacyValue | None
    online: PrivacyValue | None
    picture: PrivacyValue | None
    read_receipts: PrivacyValue | None
    status: PrivacyValue | None
    "Who sees the statuses this number posts from the phone. It can only be changed there. Nothing until the phone told it."
    stickers: PrivacyValue | None


class Privacy(_PrivacyRequired, total=False):
    "Nothing where WhatsApp did not name the setting."

    status_people: List[str]
    "The people on the list behind `status`: those who see the statuses, or with `contacts_except` those who do not."


class PrivacyLinkPreviews(TypedDict):
    "Choose whether the phone and all linked devices of this number make previews of links."

    on: bool
    "`true` makes previews, `false` stops them."


class PrivacyNewChats(TypedDict):
    "Set the timer that new chats begin with. 0 lets messages stay."

    seconds: int
    "0, 86400, 604800 or 7776000."


PrivacyValue: TypeAlias = Union["Literal[\"everyone\", \"contacts\", \"nobody\"]", "Literal[\"contacts_except\"]", "Literal[\"chosen_contacts\"]", "Literal[\"chosen_list\"]", "Literal[\"same_as_last_seen\"]", "Literal[\"known\"]", "Literal[\"off\"]", "Literal[\"on\"]"]


class Product(TypedDict):
    code: str | None
    "The number the business itself uses."
    description: str | None
    hidden: bool
    id: str
    in_stock: bool | None
    name: str | None
    pictures: List[str]
    price: Price | None
    review: str | None
    "What WhatsApp decided about it: `approved`, `pending` or `rejected`. Nobody sees it before it is approved."
    sale_price: Price | None
    url: str | None


class _ProductGroupRequired(TypedDict):
    products: List[str]
    "The ids of the products, from `business.products`."


class ProductGroup(_ProductGroupRequired, total=False):
    "Products of one catalog under one heading."

    title: str


class ProductGroupAnswer(TypedDict):
    "Products of one catalog under one heading."

    products: List[str]
    "The ids of the products, from `business.products`."
    title: str


class Products(TypedDict):
    next: str | None
    products: List[Product]


class ProfilePresence(TypedDict):
    "Show this number as online or offline. While it is online, its phone stays silent for new messages."

    presence: Presence
    "Whether people see this number as online."


class ProfileSetAbout(TypedDict, total=False):
    "Change the about text."

    about: str
    "The line under the name. Empty takes it away."


class ProfileSetName(TypedDict):
    "Change the name other people see."

    name: str
    "The name people see who have not saved this number."


class _ProfileSetNoteRequired(TypedDict):
    text: str
    "The note people see at the picture of this number."


class ProfileSetNote(_ProfileSetNoteRequired, total=False):
    "Set a short text status with an emoji that can end by itself."

    emoji: str | None
    "One emoji beside the note."
    ends_after_seconds: int | None
    "How long the note stays. Without it, until you remove it."


class ProfileSetPicture(TypedDict):
    "Change the profile picture."

    picture: Media


class Progress(TypedDict):
    chats: int
    chats_done: int
    chats_failed: int
    current_chat: str | None
    ended_at: int | None
    error: str | None
    messages: int
    messages_done: int
    messages_failed: int
    started_at: int | None
    state: str
    "`idle`, `running`, `completed` or `failed`."


class ProxyInfo(TypedDict):
    direct: bool
    "It goes without any proxy, whatever the shared list holds."
    in_use: str | None
    "The proxy it goes through: its own, or the one for the whole server."
    proxy: str | None
    "The device's own proxy, without its name and password."
    reconnected: bool
    "Whether the device was connected and now connects again."


class ProxyTried(TypedDict):
    "What a trial of a proxy found."

    error: str | None
    exit: Exit | None
    "The address the proxy leaves from, and its country."
    reachable: bool
    status: int | None
    "The HTTP status WhatsApp Web answered with."
    took_ms: int


class _PurgeRequired(TypedDict):
    unused_days: int
    "Numbers that sent and got nothing for so many days, and that are not connected now."


class Purge(_PurgeRequired, total=False):
    dry_run: bool
    "Only tell which ones it would delete. Send `false` to delete them."


class Purged(TypedDict):
    devices: List[Unused]
    dry_run: bool
    "Nothing was deleted. This is only the list."


class Reaction(TypedDict):
    at: int
    emoji: str
    sender: str


class _ReaderRequired(TypedDict):
    delivered_at: int | None
    "Unix seconds. Empty when WhatsApp told only a later step."
    id: str
    played_at: int | None
    "Only for voice notes."
    read_at: int | None
    "Stays empty for people who switched their read receipts off."


class Reader(_ReaderRequired, total=False):
    "One person and how far the message got with them."

    name: str | None


class Readers(TypedDict):
    delivered: int
    "How many people the message reached, those who read it included."
    people: List[Reader]
    "The newest first."
    played: int
    read: int
    "How many people read it. For a status these are its viewers."


class _ReadyRequired(TypedDict):
    id: str
    mime: str
    size: int


class Ready(_ReadyRequired, total=False):
    "A stored file. Use its id as `{\"id\": ...}` wherever an operation takes a file."

    animated: bool
    height: int | None
    pages: int | None
    "How many pages a document has."
    seconds: int | None
    sha256: str | None
    "SHA-256 of a received file, in base64."
    thumbnail: str | None
    "A small JPEG in base64."
    waveform: str | None
    "64 steps of loudness in base64."
    width: int | None


class Recipient(TypedDict):
    error: str | None
    message_id: str | None
    n: int
    sent_at: int | None
    "When it went to WhatsApp."
    status: str
    "`pending`, `sending`, `sent`, `delivered`, `read`, `failed`, `skipped` or `cancelled`."
    to: str
    variables: Dict[str, str]


class _RelayRequired(TypedDict):
    gateway: str | None
    name: str | None
    number: str
    since: int
    url: str


class Relay(_RelayRequired, total=False):
    "The program that carries the messages of a device."

    secret: str | None
    "Only in the answer to `relay.connect`. Nothing shows it again."


_RelayMessageRequired = TypedDict("_RelayMessageRequired", {"content": "Content", "from": "Address"})


class RelayMessage(_RelayMessageRequired, total=False):
    "A message that somebody wrote to this device."

    at: int | None
    "When it was written, in unix seconds. Now when left out."
    group: Address | None
    "The address of the group it was written in. Left out for a message to this device alone."
    id: str | None
    "Your own id of the message, up to 128 characters. The same id is taken once, so you can safely send it again."
    name: str | None
    "The name of the person who wrote it."
    reply_to: str | None
    "The id of the message it answers."


RelayState: TypeAlias = Union["Literal[\"delivered\", \"read\", \"failed\"]", "Literal[\"played\"]"]


class _RelayStatusRequired(TypedDict):
    ids: List[str]
    "The ids that WavePost gave with the messages, up to 100."
    state: RelayState
    "What became of them."


_RelayStatusOptional = TypedDict("_RelayStatusOptional", {"at": "int | None", "from": "Address | None", "reason": "str | None"}, total=False)


class RelayStatus(_RelayStatusRequired, _RelayStatusOptional):
    pass


class RelayTaken(TypedDict):
    "The id a message has here."

    id: str


class _RelayWishRequired(TypedDict):
    number: Address
    "The phone number that this device stands for, with country code."
    url: str
    "Where your program takes messages. Each one arrives as a POST with a JSON body."


class RelayWish(_RelayWishRequired, total=False):
    "It has no `Debug`, so the secret cannot end up in a log."

    gateway: str | None
    "Where your program reaches this gateway, such as `https://wavepost.example.com`. It stands in front of the links to files."
    name: str | None
    "The name of the device as others see it."
    secret: str | None
    "Signs every request in the header `X-Hub-Signature-256`, as webhooks are signed. WavePost makes one when you give none."


class Release(TypedDict):
    page: str
    "The page that says what is new in it."
    version: str


Repeat: TypeAlias = Literal["once", "hourly", "daily", "weekly", "monthly"]


class Report(TypedDict):
    message_id: str
    reporters: List[str]


class RequestCode(TypedDict):
    by: CodeBy
    "Whether the code comes by SMS or in a call."
    language: str
    "The language of the message or the voice, such as `id` or `en_US`."


class RequestMetrics(TypedDict):
    answered: int
    failed: int
    "Answers from 500 on."
    refused: int
    "Answers from 400 to 499, for a request with a fault or without permission."
    seconds: float
    "Time spent on all of them together."


class Resent(TypedDict):
    count: int


class Resynced(TypedDict):
    done: List[str]
    "The lists that are up to date now."
    failed: List[str]
    "The lists that could not be fetched. Try again later."


class RowError(TypedDict):
    error: str
    phone: str
    row: int
    "The line in the CSV, or the place in `recipients` counted from 1."


Rule = TypedDict("Rule", {"chats": "Where", "cooldown_seconds": "int | None", "created_at": "int", "first_only": "bool", "follow_up": "str | None", "forward_to": "Address | None", "from": "List[Address]", "go_on": "bool", "hits": "int", "hours": "HoursAnswer | None", "id": "str", "kinds": "List[str]", "label": "str | None", "last_at": "int | None", "mark_read": "bool", "match": "Match", "most_answers_per_hour": "int | None", "name": "str", "paused": "bool", "quote": "bool", "react": "str | None", "reply": "ContentAnswer | None", "typing_seconds": "int", "words": "List[str]"})


class Sample(TypedDict):
    content: ContentAnswer
    to: str


class _SayRequired(TypedDict):
    text: str
    "At most 4096 characters."


class Say(_SayRequired, total=False):
    speed: float | None
    "From 0.25 to 4. 1 is normal."
    voice: str | None
    "One of `speech.voices`. The one of the server's settings when left out."


class Scan(TypedDict):
    code: str | None
    "The text to draw as a QR code."
    expires_at: int | None
    linked: bool
    "True when the number is linked and there is nothing to scan."
    picture: str | None
    "A picture of the code that needs no API key, until the code expires."
    svg: str | None
    "The same picture as an SVG, sharp at every size."


class _ScheduleRequired(TypedDict):
    created_at: int
    day_of_month: int | None
    "For a monthly repeat, 1 to 31. A shorter month uses its last day."
    ends_at: int | None
    "No more after this moment, in Unix seconds."
    extras: Extras
    first_at: int
    "The first time, in Unix seconds."
    id: str
    last_error: str | None
    last_message_id: str | None
    last_run_at: int | None
    most: int | None
    "Stop after this many messages."
    name: str | None
    "Your own name for it."
    next_run_at: int | None
    repeat: Repeat
    runs: int
    status: str
    "`active`, `paused`, `completed`, `failed` or `cancelled`."
    timezone: str | None
    "The clock the repeats follow, such as `Europe/London`. Summer time is taken into account. UTC when left out."
    to: Destination
    updated_at: int
    weekdays: List[int]
    "For a weekly repeat: 0 or 7 is Sunday, 6 is Saturday. The day of `first_at` when left out."


class Schedule(_ScheduleRequired, total=False):
    "What to send and when."

    bot: Begin | None
    "A bot begins a conversation at that time, in place of a message."
    content: ContentAnswer | None
    "What to send. Leave it out when a bot begins instead."
    to_name: str | None
    "The person or group it writes to, when their name is known. Only in the list."


Scope: TypeAlias = Union["Literal[\"read\"]", "Literal[\"send\"]", "Literal[\"manage\"]", "Literal[\"privacy\"]", "Literal[\"delete\"]", "Literal[\"session\"]", "Literal[\"admin\"]", "Literal[\"files\"]"]
"What a key may do. A key holds any set of these."


class Seen(TypedDict):
    "Whether somebody is online now."

    last_seen: int | None
    "Unix time in seconds. Empty when the person hides it."
    state: str
    "`online`, `offline`, or `unknown` when WhatsApp says nothing: the person hides it, or never wrote with this number."


class SelfTest(TypedDict):
    "What came out of a message this number sent to itself."

    at: int
    error: str | None
    ok: bool
    reconnected: bool
    "The first connection gave no answer, so a new one was opened."
    took_ms: int
    "Until WhatsApp answered."


class _SendAlbumRequired(TypedDict):
    items: List[AlbumItem]
    "2 to 30 images or videos."
    to: Destination
    "Phone number with country code, a username such as `@demo`, or the address of a group or channel."


class SendAlbum(_SendAlbumRequired, total=False):
    "Send several images and videos as one album."

    any_hour: bool
    "Send it at once, also outside the sending hours of this device. For a login code, for example."
    by_person: bool
    "A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone."
    disappearing_seconds: int | None
    "The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay."
    forwarded: bool
    "Show the message as forwarded."
    id: str | None
    "Your own id for this message, made with `messages.new_id`. One is made up when you leave it out."
    important: bool
    "This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`."
    mention_all: bool
    "Mention everyone in the group without listing them."
    mentions: List[Address]
    "People to mention. Write `@` and their number in the text where the name should appear."
    metadata: Any
    "Your own data about this message. It comes back with the message and in its webhooks."
    reply_to: str | None
    "The id of the message this one answers."
    send_at: int | None
    "Unix time in seconds to send the message at. It is sent at once when left out."
    typing_seconds: int | None
    "Show \"typing\" for this many seconds first, or \"recording\" before a voice note. At most 60."
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk."


class _SendAnyTextRequired(TypedDict):
    text: str
    to: Destination
    "Phone number with country code, a username such as `@demo`, or the address of a group or channel."
    type: Literal["text"]


class SendAnyText(_SendAnyTextRequired, total=False):
    "Send a text message to a person, group or channel."

    any_hour: bool
    "Send it at once, also outside the sending hours of this device. For a login code, for example."
    by_person: bool
    "A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone."
    disappearing_seconds: int | None
    "The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay."
    forwarded: bool
    "Show the message as forwarded."
    id: str | None
    "Your own id for this message, made with `messages.new_id`. One is made up when you leave it out."
    important: bool
    "This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`."
    link_preview: bool
    "Show a preview of the first link in the text."
    mention_all: bool
    "Mention everyone in the group without listing them."
    mentions: List[Address]
    "People to mention. Write `@` and their number in the text where the name should appear."
    metadata: Any
    "Your own data about this message. It comes back with the message and in its webhooks."
    reply_to: str | None
    "The id of the message this one answers."
    send_at: int | None
    "Unix time in seconds to send the message at. It is sent at once when left out."
    typing_seconds: int | None
    "Show \"typing\" for this many seconds first, or \"recording\" before a voice note. At most 60."
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk."


class _SendAnyLinkRequired(TypedDict):
    to: Destination
    "Phone number with country code, a username such as `@demo`, or the address of a group or channel."
    type: Literal["link"]
    url: str


class SendAnyLink(_SendAnyLinkRequired, total=False):
    "Send a link with a preview. What you leave out is read from the page."

    any_hour: bool
    "Send it at once, also outside the sending hours of this device. For a login code, for example."
    by_person: bool
    "A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone."
    description: str | None
    disappearing_seconds: int | None
    "The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay."
    forwarded: bool
    "Show the message as forwarded."
    id: str | None
    "Your own id for this message, made with `messages.new_id`. One is made up when you leave it out."
    important: bool
    "This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`."
    mention_all: bool
    "Mention everyone in the group without listing them."
    mentions: List[Address]
    "People to mention. Write `@` and their number in the text where the name should appear."
    metadata: Any
    "Your own data about this message. It comes back with the message and in its webhooks."
    picture: Media | None
    reply_to: str | None
    "The id of the message this one answers."
    send_at: int | None
    "Unix time in seconds to send the message at. It is sent at once when left out."
    text: str | None
    "Text above the link."
    title: str | None
    typing_seconds: int | None
    "Show \"typing\" for this many seconds first, or \"recording\" before a voice note. At most 60."
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk."


class _SendAnyImageRequired(TypedDict):
    file: Media
    to: Destination
    "Phone number with country code, a username such as `@demo`, or the address of a group or channel."
    type: Literal["image"]


class SendAnyImage(_SendAnyImageRequired, total=False):
    "Send an image."

    any_hour: bool
    "Send it at once, also outside the sending hours of this device. For a login code, for example."
    by_person: bool
    "A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone."
    caption: str | None
    compress: bool
    "Shrink it to 1600 pixels first, like the phone app does."
    disappearing_seconds: int | None
    "The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay."
    forwarded: bool
    "Show the message as forwarded."
    id: str | None
    "Your own id for this message, made with `messages.new_id`. One is made up when you leave it out."
    important: bool
    "This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`."
    mention_all: bool
    "Mention everyone in the group without listing them."
    mentions: List[Address]
    "People to mention. Write `@` and their number in the text where the name should appear."
    metadata: Any
    "Your own data about this message. It comes back with the message and in its webhooks."
    reply_to: str | None
    "The id of the message this one answers."
    send_at: int | None
    "Unix time in seconds to send the message at. It is sent at once when left out."
    typing_seconds: int | None
    "Show \"typing\" for this many seconds first, or \"recording\" before a voice note. At most 60."
    view_once: bool
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk."


class _SendAnyVideoRequired(TypedDict):
    file: Media
    to: Destination
    "Phone number with country code, a username such as `@demo`, or the address of a group or channel."
    type: Literal["video"]


class SendAnyVideo(_SendAnyVideoRequired, total=False):
    "Send a video."

    any_hour: bool
    "Send it at once, also outside the sending hours of this device. For a login code, for example."
    by_person: bool
    "A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone."
    caption: str | None
    compress: bool
    "Shrink it to 1280 pixels first, like the phone app does."
    disappearing_seconds: int | None
    "The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay."
    forwarded: bool
    "Show the message as forwarded."
    id: str | None
    "Your own id for this message, made with `messages.new_id`. One is made up when you leave it out."
    important: bool
    "This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`."
    mention_all: bool
    "Mention everyone in the group without listing them."
    mentions: List[Address]
    "People to mention. Write `@` and their number in the text where the name should appear."
    metadata: Any
    "Your own data about this message. It comes back with the message and in its webhooks."
    reply_to: str | None
    "The id of the message this one answers."
    send_at: int | None
    "Unix time in seconds to send the message at. It is sent at once when left out."
    typing_seconds: int | None
    "Show \"typing\" for this many seconds first, or \"recording\" before a voice note. At most 60."
    view_once: bool
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk."


class _SendAnyGifRequired(TypedDict):
    file: Media
    to: Destination
    "Phone number with country code, a username such as `@demo`, or the address of a group or channel."
    type: Literal["gif"]


class SendAnyGif(_SendAnyGifRequired, total=False):
    "Send a short clip that plays in a loop without sound. GIF files are converted."

    any_hour: bool
    "Send it at once, also outside the sending hours of this device. For a login code, for example."
    by_person: bool
    "A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone."
    caption: str | None
    disappearing_seconds: int | None
    "The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay."
    forwarded: bool
    "Show the message as forwarded."
    id: str | None
    "Your own id for this message, made with `messages.new_id`. One is made up when you leave it out."
    important: bool
    "This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`."
    mention_all: bool
    "Mention everyone in the group without listing them."
    mentions: List[Address]
    "People to mention. Write `@` and their number in the text where the name should appear."
    metadata: Any
    "Your own data about this message. It comes back with the message and in its webhooks."
    reply_to: str | None
    "The id of the message this one answers."
    send_at: int | None
    "Unix time in seconds to send the message at. It is sent at once when left out."
    typing_seconds: int | None
    "Show \"typing\" for this many seconds first, or \"recording\" before a voice note. At most 60."
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk."


class _SendAnyVideoNoteRequired(TypedDict):
    file: Media
    to: Destination
    "Phone number with country code, a username such as `@demo`, or the address of a group or channel."
    type: Literal["video_note"]


class SendAnyVideoNote(_SendAnyVideoNoteRequired, total=False):
    "Send a round video note."

    any_hour: bool
    "Send it at once, also outside the sending hours of this device. For a login code, for example."
    by_person: bool
    "A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone."
    disappearing_seconds: int | None
    "The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay."
    forwarded: bool
    "Show the message as forwarded."
    id: str | None
    "Your own id for this message, made with `messages.new_id`. One is made up when you leave it out."
    important: bool
    "This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`."
    mention_all: bool
    "Mention everyone in the group without listing them."
    mentions: List[Address]
    "People to mention. Write `@` and their number in the text where the name should appear."
    metadata: Any
    "Your own data about this message. It comes back with the message and in its webhooks."
    reply_to: str | None
    "The id of the message this one answers."
    send_at: int | None
    "Unix time in seconds to send the message at. It is sent at once when left out."
    typing_seconds: int | None
    "Show \"typing\" for this many seconds first, or \"recording\" before a voice note. At most 60."
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk."


class _SendAnyVoiceRequired(TypedDict):
    file: Media
    to: Destination
    "Phone number with country code, a username such as `@demo`, or the address of a group or channel."
    type: Literal["voice"]


class SendAnyVoice(_SendAnyVoiceRequired, total=False):
    "Send a voice note. Any audio file is converted."

    any_hour: bool
    "Send it at once, also outside the sending hours of this device. For a login code, for example."
    by_person: bool
    "A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone."
    disappearing_seconds: int | None
    "The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay."
    forwarded: bool
    "Show the message as forwarded."
    id: str | None
    "Your own id for this message, made with `messages.new_id`. One is made up when you leave it out."
    important: bool
    "This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`."
    mention_all: bool
    "Mention everyone in the group without listing them."
    mentions: List[Address]
    "People to mention. Write `@` and their number in the text where the name should appear."
    metadata: Any
    "Your own data about this message. It comes back with the message and in its webhooks."
    reply_to: str | None
    "The id of the message this one answers."
    send_at: int | None
    "Unix time in seconds to send the message at. It is sent at once when left out."
    typing_seconds: int | None
    "Show \"typing\" for this many seconds first, or \"recording\" before a voice note. At most 60."
    view_once: bool
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk."


class _SendAnyAudioRequired(TypedDict):
    file: Media
    to: Destination
    "Phone number with country code, a username such as `@demo`, or the address of a group or channel."
    type: Literal["audio"]


class SendAnyAudio(_SendAnyAudioRequired, total=False):
    "Send an audio file."

    any_hour: bool
    "Send it at once, also outside the sending hours of this device. For a login code, for example."
    by_person: bool
    "A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone."
    disappearing_seconds: int | None
    "The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay."
    forwarded: bool
    "Show the message as forwarded."
    id: str | None
    "Your own id for this message, made with `messages.new_id`. One is made up when you leave it out."
    important: bool
    "This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`."
    mention_all: bool
    "Mention everyone in the group without listing them."
    mentions: List[Address]
    "People to mention. Write `@` and their number in the text where the name should appear."
    metadata: Any
    "Your own data about this message. It comes back with the message and in its webhooks."
    reply_to: str | None
    "The id of the message this one answers."
    send_at: int | None
    "Unix time in seconds to send the message at. It is sent at once when left out."
    typing_seconds: int | None
    "Show \"typing\" for this many seconds first, or \"recording\" before a voice note. At most 60."
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk."


class _SendAnyDocumentRequired(TypedDict):
    file: Media
    to: Destination
    "Phone number with country code, a username such as `@demo`, or the address of a group or channel."
    type: Literal["document"]


class SendAnyDocument(_SendAnyDocumentRequired, total=False):
    "Send any file as a document."

    any_hour: bool
    "Send it at once, also outside the sending hours of this device. For a login code, for example."
    by_person: bool
    "A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone."
    caption: str | None
    disappearing_seconds: int | None
    "The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay."
    forwarded: bool
    "Show the message as forwarded."
    id: str | None
    "Your own id for this message, made with `messages.new_id`. One is made up when you leave it out."
    important: bool
    "This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`."
    mention_all: bool
    "Mention everyone in the group without listing them."
    mentions: List[Address]
    "People to mention. Write `@` and their number in the text where the name should appear."
    metadata: Any
    "Your own data about this message. It comes back with the message and in its webhooks."
    reply_to: str | None
    "The id of the message this one answers."
    send_at: int | None
    "Unix time in seconds to send the message at. It is sent at once when left out."
    typing_seconds: int | None
    "Show \"typing\" for this many seconds first, or \"recording\" before a voice note. At most 60."
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk."


class _SendAnyStickerRequired(TypedDict):
    file: Media
    to: Destination
    "Phone number with country code, a username such as `@demo`, or the address of a group or channel."
    type: Literal["sticker"]


class SendAnySticker(_SendAnyStickerRequired, total=False):
    "Send a sticker. Images, GIFs and short videos are converted."

    any_hour: bool
    "Send it at once, also outside the sending hours of this device. For a login code, for example."
    by_person: bool
    "A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone."
    disappearing_seconds: int | None
    "The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay."
    forwarded: bool
    "Show the message as forwarded."
    id: str | None
    "Your own id for this message, made with `messages.new_id`. One is made up when you leave it out."
    important: bool
    "This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`."
    mention_all: bool
    "Mention everyone in the group without listing them."
    mentions: List[Address]
    "People to mention. Write `@` and their number in the text where the name should appear."
    metadata: Any
    "Your own data about this message. It comes back with the message and in its webhooks."
    reply_to: str | None
    "The id of the message this one answers."
    send_at: int | None
    "Unix time in seconds to send the message at. It is sent at once when left out."
    typing_seconds: int | None
    "Show \"typing\" for this many seconds first, or \"recording\" before a voice note. At most 60."
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk."


class _SendAnyLocationRequired(TypedDict):
    latitude: float
    longitude: float
    to: Destination
    "Phone number with country code, a username such as `@demo`, or the address of a group or channel."
    type: Literal["location"]


class SendAnyLocation(_SendAnyLocationRequired, total=False):
    "Send a place on the map."

    address: str | None
    any_hour: bool
    "Send it at once, also outside the sending hours of this device. For a login code, for example."
    by_person: bool
    "A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone."
    disappearing_seconds: int | None
    "The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay."
    forwarded: bool
    "Show the message as forwarded."
    id: str | None
    "Your own id for this message, made with `messages.new_id`. One is made up when you leave it out."
    important: bool
    "This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`."
    mention_all: bool
    "Mention everyone in the group without listing them."
    mentions: List[Address]
    "People to mention. Write `@` and their number in the text where the name should appear."
    metadata: Any
    "Your own data about this message. It comes back with the message and in its webhooks."
    name: str | None
    picture: Media | None
    "Shown on the message in place of the map."
    reply_to: str | None
    "The id of the message this one answers."
    send_at: int | None
    "Unix time in seconds to send the message at. It is sent at once when left out."
    typing_seconds: int | None
    "Show \"typing\" for this many seconds first, or \"recording\" before a voice note. At most 60."
    url: str | None
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk."


class _SendAnyLiveLocationRequired(TypedDict):
    latitude: float
    longitude: float
    to: Destination
    "Phone number with country code, a username such as `@demo`, or the address of a group or channel."
    type: Literal["live_location"]


class SendAnyLiveLocation(_SendAnyLiveLocationRequired, total=False):
    "Send a live location."

    accuracy_meters: int | None
    any_hour: bool
    "Send it at once, also outside the sending hours of this device. For a login code, for example."
    by_person: bool
    "A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone."
    caption: str | None
    disappearing_seconds: int | None
    "The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay."
    forwarded: bool
    "Show the message as forwarded."
    heading: int | None
    "Direction in degrees from north."
    id: str | None
    "Your own id for this message, made with `messages.new_id`. One is made up when you leave it out."
    important: bool
    "This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`."
    mention_all: bool
    "Mention everyone in the group without listing them."
    mentions: List[Address]
    "People to mention. Write `@` and their number in the text where the name should appear."
    metadata: Any
    "Your own data about this message. It comes back with the message and in its webhooks."
    picture: Media | None
    "Shown on the message in place of the map."
    reply_to: str | None
    "The id of the message this one answers."
    send_at: int | None
    "Unix time in seconds to send the message at. It is sent at once when left out."
    sequence: int
    "Counts up with every update of the same live location."
    speed: float | None
    "Meters per second."
    typing_seconds: int | None
    "Show \"typing\" for this many seconds first, or \"recording\" before a voice note. At most 60."
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk."


class _SendAnyContactsRequired(TypedDict):
    contacts: List[ContactCard]
    to: Destination
    "Phone number with country code, a username such as `@demo`, or the address of a group or channel."
    type: Literal["contacts"]


class SendAnyContacts(_SendAnyContactsRequired, total=False):
    "Send one or more contacts."

    any_hour: bool
    "Send it at once, also outside the sending hours of this device. For a login code, for example."
    by_person: bool
    "A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone."
    disappearing_seconds: int | None
    "The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay."
    forwarded: bool
    "Show the message as forwarded."
    id: str | None
    "Your own id for this message, made with `messages.new_id`. One is made up when you leave it out."
    important: bool
    "This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`."
    mention_all: bool
    "Mention everyone in the group without listing them."
    mentions: List[Address]
    "People to mention. Write `@` and their number in the text where the name should appear."
    metadata: Any
    "Your own data about this message. It comes back with the message and in its webhooks."
    reply_to: str | None
    "The id of the message this one answers."
    send_at: int | None
    "Unix time in seconds to send the message at. It is sent at once when left out."
    typing_seconds: int | None
    "Show \"typing\" for this many seconds first, or \"recording\" before a voice note. At most 60."
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk."


class _SendAnyPollRequired(TypedDict):
    options: List[str]
    "2 to 12 answers."
    question: str
    to: Destination
    "Phone number with country code, a username such as `@demo`, or the address of a group or channel."
    type: Literal["poll"]


class SendAnyPoll(_SendAnyPollRequired, total=False):
    "Send a poll."

    any_hour: bool
    "Send it at once, also outside the sending hours of this device. For a login code, for example."
    by_person: bool
    "A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone."
    choices: int
    "How many answers one person may pick. One when left out."
    disappearing_seconds: int | None
    "The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay."
    ends_at: int | None
    "When the voting ends, in seconds since 1970. A vote after it does not count."
    forwarded: bool
    "Show the message as forwarded."
    hidden_voters: bool
    "The people in the chat do not see who voted for what. You still do."
    id: str | None
    "Your own id for this message, made with `messages.new_id`. One is made up when you leave it out."
    important: bool
    "This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`."
    mention_all: bool
    "Mention everyone in the group without listing them."
    mentions: List[Address]
    "People to mention. Write `@` and their number in the text where the name should appear."
    metadata: Any
    "Your own data about this message. It comes back with the message and in its webhooks."
    reply_to: str | None
    "The id of the message this one answers."
    send_at: int | None
    "Unix time in seconds to send the message at. It is sent at once when left out."
    typing_seconds: int | None
    "Show \"typing\" for this many seconds first, or \"recording\" before a voice note. At most 60."
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk."


class _SendAnyQuizRequired(TypedDict):
    correct: str
    "The right answer, written exactly like in `options`."
    options: List[str]
    question: str
    to: Destination
    "Phone number with country code, a username such as `@demo`, or the address of a group or channel."
    type: Literal["quiz"]


class SendAnyQuiz(_SendAnyQuizRequired, total=False):
    "Send a quiz: a poll with one right answer."

    any_hour: bool
    "Send it at once, also outside the sending hours of this device. For a login code, for example."
    by_person: bool
    "A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone."
    disappearing_seconds: int | None
    "The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay."
    forwarded: bool
    "Show the message as forwarded."
    id: str | None
    "Your own id for this message, made with `messages.new_id`. One is made up when you leave it out."
    important: bool
    "This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`."
    mention_all: bool
    "Mention everyone in the group without listing them."
    mentions: List[Address]
    "People to mention. Write `@` and their number in the text where the name should appear."
    metadata: Any
    "Your own data about this message. It comes back with the message and in its webhooks."
    reply_to: str | None
    "The id of the message this one answers."
    send_at: int | None
    "Unix time in seconds to send the message at. It is sent at once when left out."
    typing_seconds: int | None
    "Show \"typing\" for this many seconds first, or \"recording\" before a voice note. At most 60."
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk."


class _SendAnyEventRequired(TypedDict):
    name: str
    starts_at: int
    "Unix time in seconds."
    to: Destination
    "Phone number with country code, a username such as `@demo`, or the address of a group or channel."
    type: Literal["event"]


class SendAnyEvent(_SendAnyEventRequired, total=False):
    "Send an event that people can answer."

    any_hour: bool
    "Send it at once, also outside the sending hours of this device. For a login code, for example."
    by_person: bool
    "A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone."
    canceled: bool
    "Set when it was called off, which `messages.call_off` does."
    description: str | None
    disappearing_seconds: int | None
    "The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay."
    ends_at: int | None
    extra_guests: bool
    "Let people bring guests."
    forwarded: bool
    "Show the message as forwarded."
    id: str | None
    "Your own id for this message, made with `messages.new_id`. One is made up when you leave it out."
    important: bool
    "This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`."
    join_link: str | None
    mention_all: bool
    "Mention everyone in the group without listing them."
    mentions: List[Address]
    "People to mention. Write `@` and their number in the text where the name should appear."
    metadata: Any
    "Your own data about this message. It comes back with the message and in its webhooks."
    place: Place | None
    reply_to: str | None
    "The id of the message this one answers."
    send_at: int | None
    "Unix time in seconds to send the message at. It is sent at once when left out."
    typing_seconds: int | None
    "Show \"typing\" for this many seconds first, or \"recording\" before a voice note. At most 60."
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk."


class _SendAnyListRequired(TypedDict):
    button: str
    "The text on the button that opens the list."
    sections: List[ListSection]
    text: str
    to: Destination
    "Phone number with country code, a username such as `@demo`, or the address of a group or channel."
    type: Literal["list"]


class SendAnyList(_SendAnyListRequired, total=False):
    "Send a list that opens with a button."

    any_hour: bool
    "Send it at once, also outside the sending hours of this device. For a login code, for example."
    by_person: bool
    "A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone."
    disappearing_seconds: int | None
    "The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay."
    footer: str | None
    forwarded: bool
    "Show the message as forwarded."
    id: str | None
    "Your own id for this message, made with `messages.new_id`. One is made up when you leave it out."
    important: bool
    "This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`."
    mention_all: bool
    "Mention everyone in the group without listing them."
    mentions: List[Address]
    "People to mention. Write `@` and their number in the text where the name should appear."
    metadata: Any
    "Your own data about this message. It comes back with the message and in its webhooks."
    reply_to: str | None
    "The id of the message this one answers."
    send_at: int | None
    "Unix time in seconds to send the message at. It is sent at once when left out."
    title: str | None
    typing_seconds: int | None
    "Show \"typing\" for this many seconds first, or \"recording\" before a voice note. At most 60."
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk."


class _SendAnyButtonsRequired(TypedDict):
    buttons: List[Button]
    text: str
    to: Destination
    "Phone number with country code, a username such as `@demo`, or the address of a group or channel."
    type: Literal["buttons"]


class SendAnyButtons(_SendAnyButtonsRequired, total=False):
    "Send a text with buttons, and an image or video above it if you like."

    any_hour: bool
    "Send it at once, also outside the sending hours of this device. For a login code, for example."
    by_person: bool
    "A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone."
    disappearing_seconds: int | None
    "The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay."
    file: Media | None
    footer: str | None
    forwarded: bool
    "Show the message as forwarded."
    id: str | None
    "Your own id for this message, made with `messages.new_id`. One is made up when you leave it out."
    important: bool
    "This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`."
    mention_all: bool
    "Mention everyone in the group without listing them."
    mentions: List[Address]
    "People to mention. Write `@` and their number in the text where the name should appear."
    metadata: Any
    "Your own data about this message. It comes back with the message and in its webhooks."
    reply_to: str | None
    "The id of the message this one answers."
    send_at: int | None
    "Unix time in seconds to send the message at. It is sent at once when left out."
    title: str | None
    typing_seconds: int | None
    "Show \"typing\" for this many seconds first, or \"recording\" before a voice note. At most 60."
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk."


class _SendAnyCarouselRequired(TypedDict):
    cards: List[Card]
    "2 to 10 cards."
    text: str
    to: Destination
    "Phone number with country code, a username such as `@demo`, or the address of a group or channel."
    type: Literal["carousel"]


class SendAnyCarousel(_SendAnyCarouselRequired, total=False):
    "Send cards that people swipe through."

    any_hour: bool
    "Send it at once, also outside the sending hours of this device. For a login code, for example."
    by_person: bool
    "A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone."
    disappearing_seconds: int | None
    "The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay."
    footer: str | None
    forwarded: bool
    "Show the message as forwarded."
    id: str | None
    "Your own id for this message, made with `messages.new_id`. One is made up when you leave it out."
    important: bool
    "This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`."
    mention_all: bool
    "Mention everyone in the group without listing them."
    mentions: List[Address]
    "People to mention. Write `@` and their number in the text where the name should appear."
    metadata: Any
    "Your own data about this message. It comes back with the message and in its webhooks."
    reply_to: str | None
    "The id of the message this one answers."
    send_at: int | None
    "Unix time in seconds to send the message at. It is sent at once when left out."
    typing_seconds: int | None
    "Show \"typing\" for this many seconds first, or \"recording\" before a voice note. At most 60."
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk."


class _SendAnyProductRequired(TypedDict):
    owner: Address
    "The business that owns the catalog."
    product_id: str
    title: str
    to: Destination
    "Phone number with country code, a username such as `@demo`, or the address of a group or channel."
    type: Literal["product"]


class SendAnyProduct(_SendAnyProductRequired, total=False):
    "Send a product of a WhatsApp catalog."

    any_hour: bool
    "Send it at once, also outside the sending hours of this device. For a login code, for example."
    by_person: bool
    "A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone."
    currency: str | None
    "Three letters, such as `USD`."
    description: str | None
    disappearing_seconds: int | None
    "The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay."
    file: Media | None
    footer: str | None
    forwarded: bool
    "Show the message as forwarded."
    id: str | None
    "Your own id for this message, made with `messages.new_id`. One is made up when you leave it out."
    important: bool
    "This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`."
    mention_all: bool
    "Mention everyone in the group without listing them."
    mentions: List[Address]
    "People to mention. Write `@` and their number in the text where the name should appear."
    metadata: Any
    "Your own data about this message. It comes back with the message and in its webhooks."
    price: float | None
    reply_to: str | None
    "The id of the message this one answers."
    sale_price: float | None
    "Lower than the price, which is then shown crossed out."
    send_at: int | None
    "Unix time in seconds to send the message at. It is sent at once when left out."
    text: str | None
    typing_seconds: int | None
    "Show \"typing\" for this many seconds first, or \"recording\" before a voice note. At most 60."
    url: str | None
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk."


class _SendAnyProductsRequired(TypedDict):
    button: str
    "The text on the button that opens the list."
    owner: Address
    "The business that owns the catalog."
    sections: List[ProductGroup]
    "At most 30 products in all. The picture of the first one is on the message."
    text: str
    to: Destination
    "Phone number with country code, a username such as `@demo`, or the address of a group or channel."
    type: Literal["products"]


class SendAnyProducts(_SendAnyProductsRequired, total=False):
    "Send several products of a WhatsApp catalog in one message."

    any_hour: bool
    "Send it at once, also outside the sending hours of this device. For a login code, for example."
    by_person: bool
    "A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone."
    disappearing_seconds: int | None
    "The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay."
    footer: str | None
    forwarded: bool
    "Show the message as forwarded."
    id: str | None
    "Your own id for this message, made with `messages.new_id`. One is made up when you leave it out."
    important: bool
    "This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`."
    mention_all: bool
    "Mention everyone in the group without listing them."
    mentions: List[Address]
    "People to mention. Write `@` and their number in the text where the name should appear."
    metadata: Any
    "Your own data about this message. It comes back with the message and in its webhooks."
    reply_to: str | None
    "The id of the message this one answers."
    send_at: int | None
    "Unix time in seconds to send the message at. It is sent at once when left out."
    title: str | None
    typing_seconds: int | None
    "Show \"typing\" for this many seconds first, or \"recording\" before a voice note. At most 60."
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk."


class _SendAnyCatalogRequired(TypedDict):
    owner: Address
    "The business that owns the catalog."
    title: str
    to: Destination
    "Phone number with country code, a username such as `@demo`, or the address of a group or channel."
    type: Literal["catalog"]


class SendAnyCatalog(_SendAnyCatalogRequired, total=False):
    "Send the whole catalog of a business."

    any_hour: bool
    "Send it at once, also outside the sending hours of this device. For a login code, for example."
    by_person: bool
    "A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone."
    description: str | None
    disappearing_seconds: int | None
    "The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay."
    file: Media | None
    footer: str | None
    forwarded: bool
    "Show the message as forwarded."
    id: str | None
    "Your own id for this message, made with `messages.new_id`. One is made up when you leave it out."
    important: bool
    "This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`."
    mention_all: bool
    "Mention everyone in the group without listing them."
    mentions: List[Address]
    "People to mention. Write `@` and their number in the text where the name should appear."
    metadata: Any
    "Your own data about this message. It comes back with the message and in its webhooks."
    reply_to: str | None
    "The id of the message this one answers."
    send_at: int | None
    "Unix time in seconds to send the message at. It is sent at once when left out."
    text: str | None
    typing_seconds: int | None
    "Show \"typing\" for this many seconds first, or \"recording\" before a voice note. At most 60."
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk."


class _SendAnyOrderRequired(TypedDict):
    order: str
    "The id of the order."
    to: Destination
    "Phone number with country code, a username such as `@demo`, or the address of a group or channel."
    token: str
    "Opens the order. WhatsApp makes it together with the id."
    type: Literal["order"]


class SendAnyOrder(_SendAnyOrderRequired, total=False):
    "Send an order that was put together in a catalog. `business.order` reads its products with `order` and `token`."

    any_hour: bool
    "Send it at once, also outside the sending hours of this device. For a login code, for example."
    by_person: bool
    "A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone."
    currency: str | None
    disappearing_seconds: int | None
    "The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay."
    forwarded: bool
    "Show the message as forwarded."
    id: str | None
    "Your own id for this message, made with `messages.new_id`. One is made up when you leave it out."
    important: bool
    "This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`."
    items: int | None
    "How many products."
    mention_all: bool
    "Mention everyone in the group without listing them."
    mentions: List[Address]
    "People to mention. Write `@` and their number in the text where the name should appear."
    metadata: Any
    "Your own data about this message. It comes back with the message and in its webhooks."
    reply_to: str | None
    "The id of the message this one answers."
    seller: str | None
    "The business that sells them."
    send_at: int | None
    "Unix time in seconds to send the message at. It is sent at once when left out."
    text: str | None
    title: str | None
    total_1000: int | None
    "The total times 1000."
    typing_seconds: int | None
    "Show \"typing\" for this many seconds first, or \"recording\" before a voice note. At most 60."
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk."


class _SendAnyBillRequired(TypedDict):
    bill: Bill
    text: str
    to: Destination
    "Phone number with country code, a username such as `@demo`, or the address of a group or channel."
    type: Literal["bill"]


class SendAnyBill(_SendAnyBillRequired, total=False):
    "Send a bill with its products, the total, and how to pay it."

    any_hour: bool
    "Send it at once, also outside the sending hours of this device. For a login code, for example."
    by_person: bool
    "A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone."
    disappearing_seconds: int | None
    "The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay."
    file: Media | None
    "An image above it."
    footer: str | None
    forwarded: bool
    "Show the message as forwarded."
    id: str | None
    "Your own id for this message, made with `messages.new_id`. One is made up when you leave it out."
    important: bool
    "This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`."
    mention_all: bool
    "Mention everyone in the group without listing them."
    mentions: List[Address]
    "People to mention. Write `@` and their number in the text where the name should appear."
    metadata: Any
    "Your own data about this message. It comes back with the message and in its webhooks."
    reply_to: str | None
    "The id of the message this one answers."
    send_at: int | None
    "Unix time in seconds to send the message at. It is sent at once when left out."
    typing_seconds: int | None
    "Show \"typing\" for this many seconds first, or \"recording\" before a voice note. At most 60."
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk."


class _SendAnyOrderStatusRequired(TypedDict):
    reference: str
    "The `reference` of the bill."
    status: OrderStep
    text: str
    to: Destination
    "Phone number with country code, a username such as `@demo`, or the address of a group or channel."
    type: Literal["order_status"]


class SendAnyOrderStatus(_SendAnyOrderStatusRequired, total=False):
    "Tell how far an order is that you sent a bill for."

    any_hour: bool
    "Send it at once, also outside the sending hours of this device. For a login code, for example."
    by_person: bool
    "A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone."
    disappearing_seconds: int | None
    "The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay."
    footer: str | None
    forwarded: bool
    "Show the message as forwarded."
    id: str | None
    "Your own id for this message, made with `messages.new_id`. One is made up when you leave it out."
    important: bool
    "This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`."
    mention_all: bool
    "Mention everyone in the group without listing them."
    mentions: List[Address]
    "People to mention. Write `@` and their number in the text where the name should appear."
    metadata: Any
    "Your own data about this message. It comes back with the message and in its webhooks."
    note: str | None
    "Why, such as the reason it was cancelled."
    reply_to: str | None
    "The id of the message this one answers."
    send_at: int | None
    "Unix time in seconds to send the message at. It is sent at once when left out."
    typing_seconds: int | None
    "Show \"typing\" for this many seconds first, or \"recording\" before a voice note. At most 60."
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk."


class _SendAnyInvoiceRequired(TypedDict):
    file: Media
    to: Destination
    "Phone number with country code, a username such as `@demo`, or the address of a group or channel."
    type: Literal["invoice"]


class SendAnyInvoice(_SendAnyInvoiceRequired, total=False):
    "Send an invoice: an image or a PDF with a note, which phones show as a payment."

    any_hour: bool
    "Send it at once, also outside the sending hours of this device. For a login code, for example."
    by_person: bool
    "A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone."
    disappearing_seconds: int | None
    "The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay."
    forwarded: bool
    "Show the message as forwarded."
    id: str | None
    "Your own id for this message, made with `messages.new_id`. One is made up when you leave it out."
    important: bool
    "This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`."
    mention_all: bool
    "Mention everyone in the group without listing them."
    mentions: List[Address]
    "People to mention. Write `@` and their number in the text where the name should appear."
    metadata: Any
    "Your own data about this message. It comes back with the message and in its webhooks."
    note: str | None
    reply_to: str | None
    "The id of the message this one answers."
    send_at: int | None
    "Unix time in seconds to send the message at. It is sent at once when left out."
    token: str | None
    "Your own number of the invoice."
    typing_seconds: int | None
    "Show \"typing\" for this many seconds first, or \"recording\" before a voice note. At most 60."
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk."


class _SendAnyPaymentRequestRequired(TypedDict):
    amount: float
    currency: str
    "Three letters, such as `INR`."
    to: Destination
    "Phone number with country code, a username such as `@demo`, or the address of a group or channel."
    type: Literal["payment_request"]


class SendAnyPaymentRequest(_SendAnyPaymentRequestRequired, total=False):
    "Ask for money with WhatsApp's own payment request, in countries where WhatsApp can pay."

    any_hour: bool
    "Send it at once, also outside the sending hours of this device. For a login code, for example."
    by_person: bool
    "A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone."
    disappearing_seconds: int | None
    "The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay."
    expires_at: int | None
    "Unix time in seconds."
    forwarded: bool
    "Show the message as forwarded."
    id: str | None
    "Your own id for this message, made with `messages.new_id`. One is made up when you leave it out."
    important: bool
    "This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`."
    mention_all: bool
    "Mention everyone in the group without listing them."
    mentions: List[Address]
    "People to mention. Write `@` and their number in the text where the name should appear."
    metadata: Any
    "Your own data about this message. It comes back with the message and in its webhooks."
    note: str | None
    reply_to: str | None
    "The id of the message this one answers."
    send_at: int | None
    "Unix time in seconds to send the message at. It is sent at once when left out."
    typing_seconds: int | None
    "Show \"typing\" for this many seconds first, or \"recording\" before a voice note. At most 60."
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk."


class _SendAnyScheduledCallRequired(TypedDict):
    starts_at: int
    "Unix time in seconds."
    title: str
    to: Destination
    "Phone number with country code, a username such as `@demo`, or the address of a group or channel."
    type: Literal["scheduled_call"]


class SendAnyScheduledCall(_SendAnyScheduledCallRequired, total=False):
    "Plan a call that people can say yes to. `messages.call_off` takes it back."

    any_hour: bool
    "Send it at once, also outside the sending hours of this device. For a login code, for example."
    by_person: bool
    "A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone."
    canceled: bool
    "Set when it was called off, which `messages.call_off` does."
    disappearing_seconds: int | None
    "The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay."
    forwarded: bool
    "Show the message as forwarded."
    id: str | None
    "Your own id for this message, made with `messages.new_id`. One is made up when you leave it out."
    important: bool
    "This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`."
    mention_all: bool
    "Mention everyone in the group without listing them."
    mentions: List[Address]
    "People to mention. Write `@` and their number in the text where the name should appear."
    metadata: Any
    "Your own data about this message. It comes back with the message and in its webhooks."
    reply_to: str | None
    "The id of the message this one answers."
    send_at: int | None
    "Unix time in seconds to send the message at. It is sent at once when left out."
    typing_seconds: int | None
    "Show \"typing\" for this many seconds first, or \"recording\" before a voice note. At most 60."
    video: bool
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk."


class _SendAnyChannelInviteRequired(TypedDict):
    channel: Address
    name: str
    to: Destination
    "Phone number with country code, a username such as `@demo`, or the address of a group or channel."
    type: Literal["channel_invite"]


class SendAnyChannelInvite(_SendAnyChannelInviteRequired, total=False):
    "Send a card that invites people to follow a channel."

    any_hour: bool
    "Send it at once, also outside the sending hours of this device. For a login code, for example."
    by_person: bool
    "A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone."
    caption: str | None
    disappearing_seconds: int | None
    "The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay."
    forwarded: bool
    "Show the message as forwarded."
    id: str | None
    "Your own id for this message, made with `messages.new_id`. One is made up when you leave it out."
    important: bool
    "This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`."
    mention_all: bool
    "Mention everyone in the group without listing them."
    mentions: List[Address]
    "People to mention. Write `@` and their number in the text where the name should appear."
    metadata: Any
    "Your own data about this message. It comes back with the message and in its webhooks."
    picture: Media | None
    "The picture on the card."
    reply_to: str | None
    "The id of the message this one answers."
    send_at: int | None
    "Unix time in seconds to send the message at. It is sent at once when left out."
    typing_seconds: int | None
    "Show \"typing\" for this many seconds first, or \"recording\" before a voice note. At most 60."
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk."


class _SendAnyRawRequired(TypedDict):
    message: Any
    "Such as `{\"extendedTextMessage\": {\"text\": \"Hello\"}}`. Bytes are base64. It goes out as it is, without mentions or an answer added."
    to: Destination
    "Phone number with country code, a username such as `@demo`, or the address of a group or channel."
    type: Literal["raw"]


class SendAnyRaw(_SendAnyRawRequired, total=False):
    "Send anything WhatsApp can carry, written in the form of WhatsApp's own protocol. `messages.raw` shows the form of a message you have."

    any_hour: bool
    "Send it at once, also outside the sending hours of this device. For a login code, for example."
    by_person: bool
    "A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone."
    disappearing_seconds: int | None
    "The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay."
    forwarded: bool
    "Show the message as forwarded."
    id: str | None
    "Your own id for this message, made with `messages.new_id`. One is made up when you leave it out."
    important: bool
    "This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`."
    mention_all: bool
    "Mention everyone in the group without listing them."
    mentions: List[Address]
    "People to mention. Write `@` and their number in the text where the name should appear."
    metadata: Any
    "Your own data about this message. It comes back with the message and in its webhooks."
    reply_to: str | None
    "The id of the message this one answers."
    send_at: int | None
    "Unix time in seconds to send the message at. It is sent at once when left out."
    typing_seconds: int | None
    "Show \"typing\" for this many seconds first, or \"recording\" before a voice note. At most 60."
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk."


class _SendAnyGroupInviteRequired(TypedDict):
    code: str
    "The code at the end of the invite link, or the one a group operation returned for this person."
    group: Address
    name: str
    to: Destination
    "Phone number with country code, a username such as `@demo`, or the address of a group or channel."
    type: Literal["group_invite"]


class SendAnyGroupInvite(_SendAnyGroupInviteRequired, total=False):
    "Send a private invitation to a group."

    any_hour: bool
    "Send it at once, also outside the sending hours of this device. For a login code, for example."
    by_person: bool
    "A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone."
    caption: str | None
    disappearing_seconds: int | None
    "The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay."
    expires_at: int | None
    forwarded: bool
    "Show the message as forwarded."
    id: str | None
    "Your own id for this message, made with `messages.new_id`. One is made up when you leave it out."
    important: bool
    "This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`."
    mention_all: bool
    "Mention everyone in the group without listing them."
    mentions: List[Address]
    "People to mention. Write `@` and their number in the text where the name should appear."
    metadata: Any
    "Your own data about this message. It comes back with the message and in its webhooks."
    reply_to: str | None
    "The id of the message this one answers."
    send_at: int | None
    "Unix time in seconds to send the message at. It is sent at once when left out."
    typing_seconds: int | None
    "Show \"typing\" for this many seconds first, or \"recording\" before a voice note. At most 60."
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk."


class _SendAnyChannelAdminInviteRequired(TypedDict):
    channel: Address
    name: str
    to: Destination
    "Phone number with country code, a username such as `@demo`, or the address of a group or channel."
    type: Literal["channel_admin_invite"]


class SendAnyChannelAdminInvite(_SendAnyChannelAdminInviteRequired, total=False):
    "Send somebody the invitation to run a channel with you, made by `channels.invite_admin`."

    any_hour: bool
    "Send it at once, also outside the sending hours of this device. For a login code, for example."
    by_person: bool
    "A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone."
    caption: str | None
    disappearing_seconds: int | None
    "The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay."
    expires_at: int | None
    forwarded: bool
    "Show the message as forwarded."
    id: str | None
    "Your own id for this message, made with `messages.new_id`. One is made up when you leave it out."
    important: bool
    "This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`."
    mention_all: bool
    "Mention everyone in the group without listing them."
    mentions: List[Address]
    "People to mention. Write `@` and their number in the text where the name should appear."
    metadata: Any
    "Your own data about this message. It comes back with the message and in its webhooks."
    reply_to: str | None
    "The id of the message this one answers."
    send_at: int | None
    "Unix time in seconds to send the message at. It is sent at once when left out."
    typing_seconds: int | None
    "Show \"typing\" for this many seconds first, or \"recording\" before a voice note. At most 60."
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk."


class _SendAnyAlbumRequired(TypedDict):
    items: List[AlbumItem]
    "2 to 30 images or videos."
    to: Destination
    "Phone number with country code, a username such as `@demo`, or the address of a group or channel."
    type: Literal["album"]


class SendAnyAlbum(_SendAnyAlbumRequired, total=False):
    "Send several images and videos as one album."

    any_hour: bool
    "Send it at once, also outside the sending hours of this device. For a login code, for example."
    by_person: bool
    "A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone."
    disappearing_seconds: int | None
    "The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay."
    forwarded: bool
    "Show the message as forwarded."
    id: str | None
    "Your own id for this message, made with `messages.new_id`. One is made up when you leave it out."
    important: bool
    "This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`."
    mention_all: bool
    "Mention everyone in the group without listing them."
    mentions: List[Address]
    "People to mention. Write `@` and their number in the text where the name should appear."
    metadata: Any
    "Your own data about this message. It comes back with the message and in its webhooks."
    reply_to: str | None
    "The id of the message this one answers."
    send_at: int | None
    "Unix time in seconds to send the message at. It is sent at once when left out."
    typing_seconds: int | None
    "Show \"typing\" for this many seconds first, or \"recording\" before a voice note. At most 60."
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk."


class _SendAnyPhoneRequestRequired(TypedDict):
    to: Destination
    "Phone number with country code, a username such as `@demo`, or the address of a group or channel."
    type: Literal["phone_request"]


class SendAnyPhoneRequest(_SendAnyPhoneRequestRequired, total=False):
    "Ask a person who hides their number to share it."

    any_hour: bool
    "Send it at once, also outside the sending hours of this device. For a login code, for example."
    by_person: bool
    "A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone."
    disappearing_seconds: int | None
    "The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay."
    forwarded: bool
    "Show the message as forwarded."
    id: str | None
    "Your own id for this message, made with `messages.new_id`. One is made up when you leave it out."
    important: bool
    "This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`."
    mention_all: bool
    "Mention everyone in the group without listing them."
    mentions: List[Address]
    "People to mention. Write `@` and their number in the text where the name should appear."
    metadata: Any
    "Your own data about this message. It comes back with the message and in its webhooks."
    reply_to: str | None
    "The id of the message this one answers."
    send_at: int | None
    "Unix time in seconds to send the message at. It is sent at once when left out."
    typing_seconds: int | None
    "Show \"typing\" for this many seconds first, or \"recording\" before a voice note. At most 60."
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk."


class _SendAnyLocationRequestRequired(TypedDict):
    text: str
    to: Destination
    "Phone number with country code, a username such as `@demo`, or the address of a group or channel."
    type: Literal["location_request"]


class SendAnyLocationRequest(_SendAnyLocationRequestRequired, total=False):
    "Ask where somebody is, with a button that sends their location."

    any_hour: bool
    "Send it at once, also outside the sending hours of this device. For a login code, for example."
    by_person: bool
    "A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone."
    disappearing_seconds: int | None
    "The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay."
    footer: str | None
    forwarded: bool
    "Show the message as forwarded."
    id: str | None
    "Your own id for this message, made with `messages.new_id`. One is made up when you leave it out."
    important: bool
    "This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`."
    mention_all: bool
    "Mention everyone in the group without listing them."
    mentions: List[Address]
    "People to mention. Write `@` and their number in the text where the name should appear."
    metadata: Any
    "Your own data about this message. It comes back with the message and in its webhooks."
    reply_to: str | None
    "The id of the message this one answers."
    send_at: int | None
    "Unix time in seconds to send the message at. It is sent at once when left out."
    typing_seconds: int | None
    "Show \"typing\" for this many seconds first, or \"recording\" before a voice note. At most 60."
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk."


class _SendAnyTemplateRequired(TypedDict):
    language: str
    "The language of the template as Meta writes it, such as `id` or `en_US`."
    name: str
    to: Destination
    "Phone number with country code, a username such as `@demo`, or the address of a group or channel."
    type: Literal["template"]


class SendAnyTemplate(_SendAnyTemplateRequired, total=False):
    "Send a template that Meta approved, the only way to write first with a number on the official API. `cloud.templates` lists them."

    any_hour: bool
    "Send it at once, also outside the sending hours of this device. For a login code, for example."
    by_person: bool
    "A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone."
    components: List[Any]
    "What fills the blanks, in Meta's own form: `[{\"type\": \"body\", \"parameters\": [{\"type\": \"text\", \"text\": \"Ben\"}]}]`."
    disappearing_seconds: int | None
    "The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay."
    forwarded: bool
    "Show the message as forwarded."
    id: str | None
    "Your own id for this message, made with `messages.new_id`. One is made up when you leave it out."
    important: bool
    "This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`."
    mention_all: bool
    "Mention everyone in the group without listing them."
    mentions: List[Address]
    "People to mention. Write `@` and their number in the text where the name should appear."
    metadata: Any
    "Your own data about this message. It comes back with the message and in its webhooks."
    reply_to: str | None
    "The id of the message this one answers."
    send_at: int | None
    "Unix time in seconds to send the message at. It is sent at once when left out."
    typing_seconds: int | None
    "Show \"typing\" for this many seconds first, or \"recording\" before a voice note. At most 60."
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk."


class _SendAnyFlowRequired(TypedDict):
    button: str
    "The text on the button that opens the form."
    flow: str
    "The id of the flow, or its name."
    text: str
    to: Destination
    "Phone number with country code, a username such as `@demo`, or the address of a group or channel."
    type: Literal["flow"]


class SendAnyFlow(_SendAnyFlowRequired, total=False):
    "Send a form of several screens (a WhatsApp Flow) with a button that opens it. Only a number on the official API can."

    any_hour: bool
    "Send it at once, also outside the sending hours of this device. For a login code, for example."
    by_person: bool
    "A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone."
    data: Any
    "What the first screen gets to show."
    disappearing_seconds: int | None
    "The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay."
    draft: bool
    "Send a flow that is not published yet, to try it."
    footer: str | None
    forwarded: bool
    "Show the message as forwarded."
    id: str | None
    "Your own id for this message, made with `messages.new_id`. One is made up when you leave it out."
    important: bool
    "This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`."
    mention_all: bool
    "Mention everyone in the group without listing them."
    mentions: List[Address]
    "People to mention. Write `@` and their number in the text where the name should appear."
    metadata: Any
    "Your own data about this message. It comes back with the message and in its webhooks."
    reply_to: str | None
    "The id of the message this one answers."
    screen: str | None
    "The first screen. Without it, the endpoint of the flow is asked."
    send_at: int | None
    "Unix time in seconds to send the message at. It is sent at once when left out."
    title: str | None
    token: str | None
    "Your own word for this one form. It comes back with the answers."
    typing_seconds: int | None
    "Show \"typing\" for this many seconds first, or \"recording\" before a voice note. At most 60."
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk."


SendAny: TypeAlias = Union["SendAnyText", "SendAnyLink", "SendAnyImage", "SendAnyVideo", "SendAnyGif", "SendAnyVideoNote", "SendAnyVoice", "SendAnyAudio", "SendAnyDocument", "SendAnySticker", "SendAnyLocation", "SendAnyLiveLocation", "SendAnyContacts", "SendAnyPoll", "SendAnyQuiz", "SendAnyEvent", "SendAnyList", "SendAnyButtons", "SendAnyCarousel", "SendAnyProduct", "SendAnyProducts", "SendAnyCatalog", "SendAnyOrder", "SendAnyBill", "SendAnyOrderStatus", "SendAnyInvoice", "SendAnyPaymentRequest", "SendAnyScheduledCall", "SendAnyChannelInvite", "SendAnyRaw", "SendAnyGroupInvite", "SendAnyChannelAdminInvite", "SendAnyAlbum", "SendAnyPhoneRequest", "SendAnyLocationRequest", "SendAnyTemplate", "SendAnyFlow"]
"A message of any kind. `type` says which one."


class _SendAudioRequired(TypedDict):
    file: Media
    to: Destination
    "Phone number with country code, a username such as `@demo`, or the address of a group or channel."


class SendAudio(_SendAudioRequired, total=False):
    "Send an audio file."

    any_hour: bool
    "Send it at once, also outside the sending hours of this device. For a login code, for example."
    by_person: bool
    "A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone."
    disappearing_seconds: int | None
    "The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay."
    forwarded: bool
    "Show the message as forwarded."
    id: str | None
    "Your own id for this message, made with `messages.new_id`. One is made up when you leave it out."
    important: bool
    "This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`."
    mention_all: bool
    "Mention everyone in the group without listing them."
    mentions: List[Address]
    "People to mention. Write `@` and their number in the text where the name should appear."
    metadata: Any
    "Your own data about this message. It comes back with the message and in its webhooks."
    reply_to: str | None
    "The id of the message this one answers."
    send_at: int | None
    "Unix time in seconds to send the message at. It is sent at once when left out."
    typing_seconds: int | None
    "Show \"typing\" for this many seconds first, or \"recording\" before a voice note. At most 60."
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk."


class _SendBillRequired(TypedDict):
    bill: Bill
    "What is bought, what it costs and how it can be paid."
    text: str
    "The words above the buttons, the cards or the list."
    to: Destination
    "Phone number with country code, a username such as `@demo`, or the address of a group or channel."


class SendBill(_SendBillRequired, total=False):
    "Send a bill with its products, the total, and how to pay it."

    any_hour: bool
    "Send it at once, also outside the sending hours of this device. For a login code, for example."
    by_person: bool
    "A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone."
    disappearing_seconds: int | None
    "The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay."
    file: Media | None
    "An image above it."
    footer: str | None
    "A small grey line at the end."
    forwarded: bool
    "Show the message as forwarded."
    id: str | None
    "Your own id for this message, made with `messages.new_id`. One is made up when you leave it out."
    important: bool
    "This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`."
    mention_all: bool
    "Mention everyone in the group without listing them."
    mentions: List[Address]
    "People to mention. Write `@` and their number in the text where the name should appear."
    metadata: Any
    "Your own data about this message. It comes back with the message and in its webhooks."
    reply_to: str | None
    "The id of the message this one answers."
    send_at: int | None
    "Unix time in seconds to send the message at. It is sent at once when left out."
    typing_seconds: int | None
    "Show \"typing\" for this many seconds first, or \"recording\" before a voice note. At most 60."
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk."


class _SendButtonsRequired(TypedDict):
    buttons: List[Button]
    "1 to 10 buttons: a reply, a link, a call or a code to copy."
    text: str
    "The words above the buttons, the cards or the list."
    to: Destination
    "Phone number with country code, a username such as `@demo`, or the address of a group or channel."


class SendButtons(_SendButtonsRequired, total=False):
    "Send a text with buttons, and an image or video above it if you like."

    any_hour: bool
    "Send it at once, also outside the sending hours of this device. For a login code, for example."
    by_person: bool
    "A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone."
    disappearing_seconds: int | None
    "The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay."
    file: Media | None
    footer: str | None
    "A small grey line at the end."
    forwarded: bool
    "Show the message as forwarded."
    id: str | None
    "Your own id for this message, made with `messages.new_id`. One is made up when you leave it out."
    important: bool
    "This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`."
    mention_all: bool
    "Mention everyone in the group without listing them."
    mentions: List[Address]
    "People to mention. Write `@` and their number in the text where the name should appear."
    metadata: Any
    "Your own data about this message. It comes back with the message and in its webhooks."
    reply_to: str | None
    "The id of the message this one answers."
    send_at: int | None
    "Unix time in seconds to send the message at. It is sent at once when left out."
    title: str | None
    "A bold line above the text."
    typing_seconds: int | None
    "Show \"typing\" for this many seconds first, or \"recording\" before a voice note. At most 60."
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk."


class _SendCarouselRequired(TypedDict):
    cards: List[Card]
    "2 to 10 cards."
    text: str
    "The words above the buttons, the cards or the list."
    to: Destination
    "Phone number with country code, a username such as `@demo`, or the address of a group or channel."


class SendCarousel(_SendCarouselRequired, total=False):
    "Send cards that people swipe through."

    any_hour: bool
    "Send it at once, also outside the sending hours of this device. For a login code, for example."
    by_person: bool
    "A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone."
    disappearing_seconds: int | None
    "The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay."
    footer: str | None
    "A small grey line at the end."
    forwarded: bool
    "Show the message as forwarded."
    id: str | None
    "Your own id for this message, made with `messages.new_id`. One is made up when you leave it out."
    important: bool
    "This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`."
    mention_all: bool
    "Mention everyone in the group without listing them."
    mentions: List[Address]
    "People to mention. Write `@` and their number in the text where the name should appear."
    metadata: Any
    "Your own data about this message. It comes back with the message and in its webhooks."
    reply_to: str | None
    "The id of the message this one answers."
    send_at: int | None
    "Unix time in seconds to send the message at. It is sent at once when left out."
    typing_seconds: int | None
    "Show \"typing\" for this many seconds first, or \"recording\" before a voice note. At most 60."
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk."


class _SendCatalogRequired(TypedDict):
    owner: Address
    "The business that owns the catalog."
    title: str
    "A bold line above the text."
    to: Destination
    "Phone number with country code, a username such as `@demo`, or the address of a group or channel."


class SendCatalog(_SendCatalogRequired, total=False):
    "Send the whole catalog of a business."

    any_hour: bool
    "Send it at once, also outside the sending hours of this device. For a login code, for example."
    by_person: bool
    "A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone."
    description: str | None
    "The line under the name of the catalog."
    disappearing_seconds: int | None
    "The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay."
    file: Media | None
    footer: str | None
    "A small grey line at the end."
    forwarded: bool
    "Show the message as forwarded."
    id: str | None
    "Your own id for this message, made with `messages.new_id`. One is made up when you leave it out."
    important: bool
    "This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`."
    mention_all: bool
    "Mention everyone in the group without listing them."
    mentions: List[Address]
    "People to mention. Write `@` and their number in the text where the name should appear."
    metadata: Any
    "Your own data about this message. It comes back with the message and in its webhooks."
    reply_to: str | None
    "The id of the message this one answers."
    send_at: int | None
    "Unix time in seconds to send the message at. It is sent at once when left out."
    text: str | None
    "The words above the buttons, the cards or the list."
    typing_seconds: int | None
    "Show \"typing\" for this many seconds first, or \"recording\" before a voice note. At most 60."
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk."


class _SendChannelAdminInviteRequired(TypedDict):
    channel: Address
    name: str
    "The name of the channel, shown on the invitation."
    to: Destination
    "Phone number with country code, a username such as `@demo`, or the address of a group or channel."


class SendChannelAdminInvite(_SendChannelAdminInviteRequired, total=False):
    "Send somebody the invitation to run a channel with you, made by `channels.invite_admin`."

    any_hour: bool
    "Send it at once, also outside the sending hours of this device. For a login code, for example."
    by_person: bool
    "A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone."
    caption: str | None
    "The words under the invitation."
    disappearing_seconds: int | None
    "The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay."
    expires_at: int | None
    "When the invitation ends, in Unix seconds."
    forwarded: bool
    "Show the message as forwarded."
    id: str | None
    "Your own id for this message, made with `messages.new_id`. One is made up when you leave it out."
    important: bool
    "This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`."
    mention_all: bool
    "Mention everyone in the group without listing them."
    mentions: List[Address]
    "People to mention. Write `@` and their number in the text where the name should appear."
    metadata: Any
    "Your own data about this message. It comes back with the message and in its webhooks."
    reply_to: str | None
    "The id of the message this one answers."
    send_at: int | None
    "Unix time in seconds to send the message at. It is sent at once when left out."
    typing_seconds: int | None
    "Show \"typing\" for this many seconds first, or \"recording\" before a voice note. At most 60."
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk."


class _SendChannelInviteRequired(TypedDict):
    channel: Address
    name: str
    "The name of the channel, as the invitation shows it."
    to: Destination
    "Phone number with country code, a username such as `@demo`, or the address of a group or channel."


class SendChannelInvite(_SendChannelInviteRequired, total=False):
    "Send a card that invites people to follow a channel."

    any_hour: bool
    "Send it at once, also outside the sending hours of this device. For a login code, for example."
    by_person: bool
    "A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone."
    caption: str | None
    "The words under the file. The marks for bold and italic work here too."
    disappearing_seconds: int | None
    "The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay."
    forwarded: bool
    "Show the message as forwarded."
    id: str | None
    "Your own id for this message, made with `messages.new_id`. One is made up when you leave it out."
    important: bool
    "This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`."
    mention_all: bool
    "Mention everyone in the group without listing them."
    mentions: List[Address]
    "People to mention. Write `@` and their number in the text where the name should appear."
    metadata: Any
    "Your own data about this message. It comes back with the message and in its webhooks."
    picture: Media | None
    "The picture on the card."
    reply_to: str | None
    "The id of the message this one answers."
    send_at: int | None
    "Unix time in seconds to send the message at. It is sent at once when left out."
    typing_seconds: int | None
    "Show \"typing\" for this many seconds first, or \"recording\" before a voice note. At most 60."
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk."


class _SendContactsRequired(TypedDict):
    contacts: List[ContactCard]
    "1 to 100 people whose cards you send."
    to: Destination
    "Phone number with country code, a username such as `@demo`, or the address of a group or channel."


class SendContacts(_SendContactsRequired, total=False):
    "Send one or more contacts."

    any_hour: bool
    "Send it at once, also outside the sending hours of this device. For a login code, for example."
    by_person: bool
    "A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone."
    disappearing_seconds: int | None
    "The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay."
    forwarded: bool
    "Show the message as forwarded."
    id: str | None
    "Your own id for this message, made with `messages.new_id`. One is made up when you leave it out."
    important: bool
    "This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`."
    mention_all: bool
    "Mention everyone in the group without listing them."
    mentions: List[Address]
    "People to mention. Write `@` and their number in the text where the name should appear."
    metadata: Any
    "Your own data about this message. It comes back with the message and in its webhooks."
    reply_to: str | None
    "The id of the message this one answers."
    send_at: int | None
    "Unix time in seconds to send the message at. It is sent at once when left out."
    typing_seconds: int | None
    "Show \"typing\" for this many seconds first, or \"recording\" before a voice note. At most 60."
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk."


class _SendDocumentRequired(TypedDict):
    file: Media
    to: Destination
    "Phone number with country code, a username such as `@demo`, or the address of a group or channel."


class SendDocument(_SendDocumentRequired, total=False):
    "Send any file as a document."

    any_hour: bool
    "Send it at once, also outside the sending hours of this device. For a login code, for example."
    by_person: bool
    "A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone."
    caption: str | None
    "The words under the file. The marks for bold and italic work here too."
    disappearing_seconds: int | None
    "The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay."
    forwarded: bool
    "Show the message as forwarded."
    id: str | None
    "Your own id for this message, made with `messages.new_id`. One is made up when you leave it out."
    important: bool
    "This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`."
    mention_all: bool
    "Mention everyone in the group without listing them."
    mentions: List[Address]
    "People to mention. Write `@` and their number in the text where the name should appear."
    metadata: Any
    "Your own data about this message. It comes back with the message and in its webhooks."
    reply_to: str | None
    "The id of the message this one answers."
    send_at: int | None
    "Unix time in seconds to send the message at. It is sent at once when left out."
    typing_seconds: int | None
    "Show \"typing\" for this many seconds first, or \"recording\" before a voice note. At most 60."
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk."


class _SendEventRequired(TypedDict):
    name: str
    "What the event is called."
    starts_at: int
    "Unix time in seconds."
    to: Destination
    "Phone number with country code, a username such as `@demo`, or the address of a group or channel."


class SendEvent(_SendEventRequired, total=False):
    "Send an event that people can answer."

    any_hour: bool
    "Send it at once, also outside the sending hours of this device. For a login code, for example."
    by_person: bool
    "A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone."
    canceled: bool
    "Set when it was called off, which `messages.call_off` does."
    description: str | None
    "More about the event."
    disappearing_seconds: int | None
    "The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay."
    ends_at: int | None
    "When the event ends, in Unix seconds."
    extra_guests: bool
    "Let people bring guests."
    forwarded: bool
    "Show the message as forwarded."
    id: str | None
    "Your own id for this message, made with `messages.new_id`. One is made up when you leave it out."
    important: bool
    "This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`."
    join_link: str | None
    "Where people join. A link of `calls.link` opens a WhatsApp call."
    mention_all: bool
    "Mention everyone in the group without listing them."
    mentions: List[Address]
    "People to mention. Write `@` and their number in the text where the name should appear."
    metadata: Any
    "Your own data about this message. It comes back with the message and in its webhooks."
    place: Place | None
    "Where it is."
    reply_to: str | None
    "The id of the message this one answers."
    send_at: int | None
    "Unix time in seconds to send the message at. It is sent at once when left out."
    typing_seconds: int | None
    "Show \"typing\" for this many seconds first, or \"recording\" before a voice note. At most 60."
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk."


class _SendFlowRequired(TypedDict):
    button: str
    "The text on the button that opens the form."
    flow: str
    "The id of the flow, or its name."
    text: str
    "The words above the buttons, the cards or the list."
    to: Destination
    "Phone number with country code, a username such as `@demo`, or the address of a group or channel."


class SendFlow(_SendFlowRequired, total=False):
    "Send a form of several screens (a WhatsApp Flow) with a button that opens it. Only a number on the official API can."

    any_hour: bool
    "Send it at once, also outside the sending hours of this device. For a login code, for example."
    by_person: bool
    "A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone."
    data: Any
    "What the first screen gets to show."
    disappearing_seconds: int | None
    "The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay."
    draft: bool
    "Send a flow that is not published yet, to try it."
    footer: str | None
    "A small grey line at the end."
    forwarded: bool
    "Show the message as forwarded."
    id: str | None
    "Your own id for this message, made with `messages.new_id`. One is made up when you leave it out."
    important: bool
    "This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`."
    mention_all: bool
    "Mention everyone in the group without listing them."
    mentions: List[Address]
    "People to mention. Write `@` and their number in the text where the name should appear."
    metadata: Any
    "Your own data about this message. It comes back with the message and in its webhooks."
    reply_to: str | None
    "The id of the message this one answers."
    screen: str | None
    "The first screen. Without it, the endpoint of the flow is asked."
    send_at: int | None
    "Unix time in seconds to send the message at. It is sent at once when left out."
    title: str | None
    "A bold line above the text."
    token: str | None
    "Your own word for this one form. It comes back with the answers."
    typing_seconds: int | None
    "Show \"typing\" for this many seconds first, or \"recording\" before a voice note. At most 60."
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk."


class _SendGifRequired(TypedDict):
    file: Media
    to: Destination
    "Phone number with country code, a username such as `@demo`, or the address of a group or channel."


class SendGif(_SendGifRequired, total=False):
    "Send a short clip that plays in a loop without sound. GIF files are converted."

    any_hour: bool
    "Send it at once, also outside the sending hours of this device. For a login code, for example."
    by_person: bool
    "A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone."
    caption: str | None
    "The words under the file. The marks for bold and italic work here too."
    disappearing_seconds: int | None
    "The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay."
    forwarded: bool
    "Show the message as forwarded."
    id: str | None
    "Your own id for this message, made with `messages.new_id`. One is made up when you leave it out."
    important: bool
    "This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`."
    mention_all: bool
    "Mention everyone in the group without listing them."
    mentions: List[Address]
    "People to mention. Write `@` and their number in the text where the name should appear."
    metadata: Any
    "Your own data about this message. It comes back with the message and in its webhooks."
    reply_to: str | None
    "The id of the message this one answers."
    send_at: int | None
    "Unix time in seconds to send the message at. It is sent at once when left out."
    typing_seconds: int | None
    "Show \"typing\" for this many seconds first, or \"recording\" before a voice note. At most 60."
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk."


class _SendGroupInviteRequired(TypedDict):
    code: str
    "The code at the end of the invite link, or the one a group operation returned for this person."
    group: Address
    name: str
    "The name of the group, shown on the invitation."
    to: Destination
    "Phone number with country code, a username such as `@demo`, or the address of a group or channel."


class SendGroupInvite(_SendGroupInviteRequired, total=False):
    "Send a private invitation to a group."

    any_hour: bool
    "Send it at once, also outside the sending hours of this device. For a login code, for example."
    by_person: bool
    "A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone."
    caption: str | None
    "The words under the invitation."
    disappearing_seconds: int | None
    "The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay."
    expires_at: int | None
    "When the invitation ends, in Unix seconds."
    forwarded: bool
    "Show the message as forwarded."
    id: str | None
    "Your own id for this message, made with `messages.new_id`. One is made up when you leave it out."
    important: bool
    "This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`."
    mention_all: bool
    "Mention everyone in the group without listing them."
    mentions: List[Address]
    "People to mention. Write `@` and their number in the text where the name should appear."
    metadata: Any
    "Your own data about this message. It comes back with the message and in its webhooks."
    reply_to: str | None
    "The id of the message this one answers."
    send_at: int | None
    "Unix time in seconds to send the message at. It is sent at once when left out."
    typing_seconds: int | None
    "Show \"typing\" for this many seconds first, or \"recording\" before a voice note. At most 60."
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk."


class _SendImageRequired(TypedDict):
    file: Media
    to: Destination
    "Phone number with country code, a username such as `@demo`, or the address of a group or channel."


class SendImage(_SendImageRequired, total=False):
    "Send an image."

    any_hour: bool
    "Send it at once, also outside the sending hours of this device. For a login code, for example."
    by_person: bool
    "A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone."
    caption: str | None
    "The words under the file. The marks for bold and italic work here too."
    compress: bool
    "Shrink it to 1600 pixels first, like the phone app does."
    disappearing_seconds: int | None
    "The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay."
    forwarded: bool
    "Show the message as forwarded."
    id: str | None
    "Your own id for this message, made with `messages.new_id`. One is made up when you leave it out."
    important: bool
    "This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`."
    mention_all: bool
    "Mention everyone in the group without listing them."
    mentions: List[Address]
    "People to mention. Write `@` and their number in the text where the name should appear."
    metadata: Any
    "Your own data about this message. It comes back with the message and in its webhooks."
    reply_to: str | None
    "The id of the message this one answers."
    send_at: int | None
    "Unix time in seconds to send the message at. It is sent at once when left out."
    typing_seconds: int | None
    "Show \"typing\" for this many seconds first, or \"recording\" before a voice note. At most 60."
    view_once: bool
    "It opens once and is gone."
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk."


class _SendInvoiceRequired(TypedDict):
    file: Media
    to: Destination
    "Phone number with country code, a username such as `@demo`, or the address of a group or channel."


class SendInvoice(_SendInvoiceRequired, total=False):
    "Send an invoice: an image or a PDF with a note, which phones show as a payment."

    any_hour: bool
    "Send it at once, also outside the sending hours of this device. For a login code, for example."
    by_person: bool
    "A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone."
    disappearing_seconds: int | None
    "The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay."
    forwarded: bool
    "Show the message as forwarded."
    id: str | None
    "Your own id for this message, made with `messages.new_id`. One is made up when you leave it out."
    important: bool
    "This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`."
    mention_all: bool
    "Mention everyone in the group without listing them."
    mentions: List[Address]
    "People to mention. Write `@` and their number in the text where the name should appear."
    metadata: Any
    "Your own data about this message. It comes back with the message and in its webhooks."
    note: str | None
    "A line that goes with it."
    reply_to: str | None
    "The id of the message this one answers."
    send_at: int | None
    "Unix time in seconds to send the message at. It is sent at once when left out."
    token: str | None
    "Your own number of the invoice."
    typing_seconds: int | None
    "Show \"typing\" for this many seconds first, or \"recording\" before a voice note. At most 60."
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk."


class _SendLinkRequired(TypedDict):
    to: Destination
    "Phone number with country code, a username such as `@demo`, or the address of a group or channel."
    url: str
    "The address, with `https://`."


class SendLink(_SendLinkRequired, total=False):
    "Send a link with a preview. What you leave out is read from the page."

    any_hour: bool
    "Send it at once, also outside the sending hours of this device. For a login code, for example."
    by_person: bool
    "A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone."
    description: str | None
    "The line under the title of the preview."
    disappearing_seconds: int | None
    "The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay."
    forwarded: bool
    "Show the message as forwarded."
    id: str | None
    "Your own id for this message, made with `messages.new_id`. One is made up when you leave it out."
    important: bool
    "This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`."
    mention_all: bool
    "Mention everyone in the group without listing them."
    mentions: List[Address]
    "People to mention. Write `@` and their number in the text where the name should appear."
    metadata: Any
    "Your own data about this message. It comes back with the message and in its webhooks."
    picture: Media | None
    reply_to: str | None
    "The id of the message this one answers."
    send_at: int | None
    "Unix time in seconds to send the message at. It is sent at once when left out."
    text: str | None
    "Text above the link."
    title: str | None
    "The title of the preview. Without it the page is asked for one."
    typing_seconds: int | None
    "Show \"typing\" for this many seconds first, or \"recording\" before a voice note. At most 60."
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk."


class _SendListRequired(TypedDict):
    button: str
    "The text on the button that opens the list."
    sections: List[ListSection]
    "1 to 10 parts of the list, with 10 rows in all."
    text: str
    "The words above the buttons, the cards or the list."
    to: Destination
    "Phone number with country code, a username such as `@demo`, or the address of a group or channel."


class SendList(_SendListRequired, total=False):
    "Send a list that opens with a button."

    any_hour: bool
    "Send it at once, also outside the sending hours of this device. For a login code, for example."
    by_person: bool
    "A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone."
    disappearing_seconds: int | None
    "The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay."
    footer: str | None
    "A small grey line at the end."
    forwarded: bool
    "Show the message as forwarded."
    id: str | None
    "Your own id for this message, made with `messages.new_id`. One is made up when you leave it out."
    important: bool
    "This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`."
    mention_all: bool
    "Mention everyone in the group without listing them."
    mentions: List[Address]
    "People to mention. Write `@` and their number in the text where the name should appear."
    metadata: Any
    "Your own data about this message. It comes back with the message and in its webhooks."
    reply_to: str | None
    "The id of the message this one answers."
    send_at: int | None
    "Unix time in seconds to send the message at. It is sent at once when left out."
    title: str | None
    "A bold line above the text."
    typing_seconds: int | None
    "Show \"typing\" for this many seconds first, or \"recording\" before a voice note. At most 60."
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk."


class _SendLiveLocationRequired(TypedDict):
    latitude: float
    "Degrees north, below zero for south."
    longitude: float
    "Degrees east, below zero for west."
    to: Destination
    "Phone number with country code, a username such as `@demo`, or the address of a group or channel."


class SendLiveLocation(_SendLiveLocationRequired, total=False):
    "Send a live location."

    accuracy_meters: int | None
    "How exact the place is."
    any_hour: bool
    "Send it at once, also outside the sending hours of this device. For a login code, for example."
    by_person: bool
    "A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone."
    caption: str | None
    "The words under the map."
    disappearing_seconds: int | None
    "The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay."
    forwarded: bool
    "Show the message as forwarded."
    heading: int | None
    "Direction in degrees from north."
    id: str | None
    "Your own id for this message, made with `messages.new_id`. One is made up when you leave it out."
    important: bool
    "This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`."
    mention_all: bool
    "Mention everyone in the group without listing them."
    mentions: List[Address]
    "People to mention. Write `@` and their number in the text where the name should appear."
    metadata: Any
    "Your own data about this message. It comes back with the message and in its webhooks."
    picture: Media | None
    "Shown on the message in place of the map."
    reply_to: str | None
    "The id of the message this one answers."
    send_at: int | None
    "Unix time in seconds to send the message at. It is sent at once when left out."
    sequence: int
    "Counts up with every update of the same live location."
    speed: float | None
    "Meters per second."
    typing_seconds: int | None
    "Show \"typing\" for this many seconds first, or \"recording\" before a voice note. At most 60."
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk."


class _SendLocationRequired(TypedDict):
    latitude: float
    "Degrees north, below zero for south."
    longitude: float
    "Degrees east, below zero for west."
    to: Destination
    "Phone number with country code, a username such as `@demo`, or the address of a group or channel."


class SendLocation(_SendLocationRequired, total=False):
    "Send a place on the map."

    address: str | None
    "The street and town, shown under the name of the place."
    any_hour: bool
    "Send it at once, also outside the sending hours of this device. For a login code, for example."
    by_person: bool
    "A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone."
    disappearing_seconds: int | None
    "The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay."
    forwarded: bool
    "Show the message as forwarded."
    id: str | None
    "Your own id for this message, made with `messages.new_id`. One is made up when you leave it out."
    important: bool
    "This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`."
    mention_all: bool
    "Mention everyone in the group without listing them."
    mentions: List[Address]
    "People to mention. Write `@` and their number in the text where the name should appear."
    metadata: Any
    "Your own data about this message. It comes back with the message and in its webhooks."
    name: str | None
    "The name of the place, shown above its address."
    picture: Media | None
    "Shown on the message in place of the map."
    reply_to: str | None
    "The id of the message this one answers."
    send_at: int | None
    "Unix time in seconds to send the message at. It is sent at once when left out."
    typing_seconds: int | None
    "Show \"typing\" for this many seconds first, or \"recording\" before a voice note. At most 60."
    url: str | None
    "A page about the place."
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk."


class _SendLocationRequestRequired(TypedDict):
    text: str
    "The words above the button that shares a place."
    to: Destination
    "Phone number with country code, a username such as `@demo`, or the address of a group or channel."


class SendLocationRequest(_SendLocationRequestRequired, total=False):
    "Ask where somebody is, with a button that sends their location."

    any_hour: bool
    "Send it at once, also outside the sending hours of this device. For a login code, for example."
    by_person: bool
    "A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone."
    disappearing_seconds: int | None
    "The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay."
    footer: str | None
    "A small grey line at the end."
    forwarded: bool
    "Show the message as forwarded."
    id: str | None
    "Your own id for this message, made with `messages.new_id`. One is made up when you leave it out."
    important: bool
    "This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`."
    mention_all: bool
    "Mention everyone in the group without listing them."
    mentions: List[Address]
    "People to mention. Write `@` and their number in the text where the name should appear."
    metadata: Any
    "Your own data about this message. It comes back with the message and in its webhooks."
    reply_to: str | None
    "The id of the message this one answers."
    send_at: int | None
    "Unix time in seconds to send the message at. It is sent at once when left out."
    typing_seconds: int | None
    "Show \"typing\" for this many seconds first, or \"recording\" before a voice note. At most 60."
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk."


class _SendOrderRequired(TypedDict):
    order: str
    "The id of the order."
    to: Destination
    "Phone number with country code, a username such as `@demo`, or the address of a group or channel."
    token: str
    "Opens the order. WhatsApp makes it together with the id."


class SendOrder(_SendOrderRequired, total=False):
    "Send an order that was put together in a catalog. `business.order` reads its products with `order` and `token`."

    any_hour: bool
    "Send it at once, also outside the sending hours of this device. For a login code, for example."
    by_person: bool
    "A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone."
    currency: str | None
    "Three letters, such as `USD` or `EUR`."
    disappearing_seconds: int | None
    "The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay."
    forwarded: bool
    "Show the message as forwarded."
    id: str | None
    "Your own id for this message, made with `messages.new_id`. One is made up when you leave it out."
    important: bool
    "This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`."
    items: int | None
    "How many products."
    mention_all: bool
    "Mention everyone in the group without listing them."
    mentions: List[Address]
    "People to mention. Write `@` and their number in the text where the name should appear."
    metadata: Any
    "Your own data about this message. It comes back with the message and in its webhooks."
    reply_to: str | None
    "The id of the message this one answers."
    seller: str | None
    "The business that sells them."
    send_at: int | None
    "Unix time in seconds to send the message at. It is sent at once when left out."
    text: str | None
    "The words above the buttons, the cards or the list."
    title: str | None
    "A bold line above the text."
    total_1000: int | None
    "The total times 1000."
    typing_seconds: int | None
    "Show \"typing\" for this many seconds first, or \"recording\" before a voice note. At most 60."
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk."


class _SendOrderStatusRequired(TypedDict):
    reference: str
    "The `reference` of the bill."
    status: OrderStep
    text: str
    "The words above the buttons, the cards or the list."
    to: Destination
    "Phone number with country code, a username such as `@demo`, or the address of a group or channel."


class SendOrderStatus(_SendOrderStatusRequired, total=False):
    "Tell how far an order is that you sent a bill for."

    any_hour: bool
    "Send it at once, also outside the sending hours of this device. For a login code, for example."
    by_person: bool
    "A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone."
    disappearing_seconds: int | None
    "The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay."
    footer: str | None
    "A small grey line at the end."
    forwarded: bool
    "Show the message as forwarded."
    id: str | None
    "Your own id for this message, made with `messages.new_id`. One is made up when you leave it out."
    important: bool
    "This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`."
    mention_all: bool
    "Mention everyone in the group without listing them."
    mentions: List[Address]
    "People to mention. Write `@` and their number in the text where the name should appear."
    metadata: Any
    "Your own data about this message. It comes back with the message and in its webhooks."
    note: str | None
    "Why, such as the reason it was cancelled."
    reply_to: str | None
    "The id of the message this one answers."
    send_at: int | None
    "Unix time in seconds to send the message at. It is sent at once when left out."
    typing_seconds: int | None
    "Show \"typing\" for this many seconds first, or \"recording\" before a voice note. At most 60."
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk."


class _SendPaymentRequestRequired(TypedDict):
    amount: float
    "How much, in the currency, such as `125000` or `9.95`."
    currency: str
    "Three letters, such as `INR`."
    to: Destination
    "Phone number with country code, a username such as `@demo`, or the address of a group or channel."


class SendPaymentRequest(_SendPaymentRequestRequired, total=False):
    "Ask for money with WhatsApp's own payment request, in countries where WhatsApp can pay."

    any_hour: bool
    "Send it at once, also outside the sending hours of this device. For a login code, for example."
    by_person: bool
    "A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone."
    disappearing_seconds: int | None
    "The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay."
    expires_at: int | None
    "Unix time in seconds."
    forwarded: bool
    "Show the message as forwarded."
    id: str | None
    "Your own id for this message, made with `messages.new_id`. One is made up when you leave it out."
    important: bool
    "This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`."
    mention_all: bool
    "Mention everyone in the group without listing them."
    mentions: List[Address]
    "People to mention. Write `@` and their number in the text where the name should appear."
    metadata: Any
    "Your own data about this message. It comes back with the message and in its webhooks."
    note: str | None
    "A line that goes with it."
    reply_to: str | None
    "The id of the message this one answers."
    send_at: int | None
    "Unix time in seconds to send the message at. It is sent at once when left out."
    typing_seconds: int | None
    "Show \"typing\" for this many seconds first, or \"recording\" before a voice note. At most 60."
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk."


class _SendPhoneRequestRequired(TypedDict):
    to: Destination
    "Phone number with country code, a username such as `@demo`, or the address of a group or channel."


class SendPhoneRequest(_SendPhoneRequestRequired, total=False):
    "Ask a person who hides their number to share it."

    any_hour: bool
    "Send it at once, also outside the sending hours of this device. For a login code, for example."
    by_person: bool
    "A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone."
    disappearing_seconds: int | None
    "The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay."
    forwarded: bool
    "Show the message as forwarded."
    id: str | None
    "Your own id for this message, made with `messages.new_id`. One is made up when you leave it out."
    important: bool
    "This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`."
    mention_all: bool
    "Mention everyone in the group without listing them."
    mentions: List[Address]
    "People to mention. Write `@` and their number in the text where the name should appear."
    metadata: Any
    "Your own data about this message. It comes back with the message and in its webhooks."
    reply_to: str | None
    "The id of the message this one answers."
    send_at: int | None
    "Unix time in seconds to send the message at. It is sent at once when left out."
    typing_seconds: int | None
    "Show \"typing\" for this many seconds first, or \"recording\" before a voice note. At most 60."
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk."


class _SendPollRequired(TypedDict):
    options: List[str]
    "2 to 12 answers."
    question: str
    "What you ask."
    to: Destination
    "Phone number with country code, a username such as `@demo`, or the address of a group or channel."


class SendPoll(_SendPollRequired, total=False):
    "Send a poll."

    any_hour: bool
    "Send it at once, also outside the sending hours of this device. For a login code, for example."
    by_person: bool
    "A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone."
    choices: int
    "How many answers one person may pick. One when left out."
    disappearing_seconds: int | None
    "The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay."
    ends_at: int | None
    "When the voting ends, in seconds since 1970. A vote after it does not count."
    forwarded: bool
    "Show the message as forwarded."
    hidden_voters: bool
    "The people in the chat do not see who voted for what. You still do."
    id: str | None
    "Your own id for this message, made with `messages.new_id`. One is made up when you leave it out."
    important: bool
    "This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`."
    mention_all: bool
    "Mention everyone in the group without listing them."
    mentions: List[Address]
    "People to mention. Write `@` and their number in the text where the name should appear."
    metadata: Any
    "Your own data about this message. It comes back with the message and in its webhooks."
    reply_to: str | None
    "The id of the message this one answers."
    send_at: int | None
    "Unix time in seconds to send the message at. It is sent at once when left out."
    typing_seconds: int | None
    "Show \"typing\" for this many seconds first, or \"recording\" before a voice note. At most 60."
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk."


class _SendProductRequired(TypedDict):
    owner: Address
    "The business that owns the catalog."
    product_id: str
    "The id of the product in your catalog."
    title: str
    "The name of the product."
    to: Destination
    "Phone number with country code, a username such as `@demo`, or the address of a group or channel."


class SendProduct(_SendProductRequired, total=False):
    "Send a product of a WhatsApp catalog."

    any_hour: bool
    "Send it at once, also outside the sending hours of this device. For a login code, for example."
    by_person: bool
    "A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone."
    currency: str | None
    "Three letters, such as `USD`."
    description: str | None
    "The words under the name of the product."
    disappearing_seconds: int | None
    "The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay."
    file: Media | None
    footer: str | None
    "A small grey line at the end."
    forwarded: bool
    "Show the message as forwarded."
    id: str | None
    "Your own id for this message, made with `messages.new_id`. One is made up when you leave it out."
    important: bool
    "This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`."
    mention_all: bool
    "Mention everyone in the group without listing them."
    mentions: List[Address]
    "People to mention. Write `@` and their number in the text where the name should appear."
    metadata: Any
    "Your own data about this message. It comes back with the message and in its webhooks."
    price: float | None
    "The price in the currency, such as `125000` or `9.95`."
    reply_to: str | None
    "The id of the message this one answers."
    sale_price: float | None
    "Lower than the price, which is then shown crossed out."
    send_at: int | None
    "Unix time in seconds to send the message at. It is sent at once when left out."
    text: str | None
    "The words under the product."
    typing_seconds: int | None
    "Show \"typing\" for this many seconds first, or \"recording\" before a voice note. At most 60."
    url: str | None
    "A page about the product."
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk."


class _SendProductsRequired(TypedDict):
    button: str
    "The text on the button that opens the list."
    owner: Address
    "The business that owns the catalog."
    sections: List[ProductGroup]
    "At most 30 products in all. The picture of the first one is on the message."
    text: str
    "The words above the buttons, the cards or the list."
    to: Destination
    "Phone number with country code, a username such as `@demo`, or the address of a group or channel."


class SendProducts(_SendProductsRequired, total=False):
    "Send several products of a WhatsApp catalog in one message."

    any_hour: bool
    "Send it at once, also outside the sending hours of this device. For a login code, for example."
    by_person: bool
    "A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone."
    disappearing_seconds: int | None
    "The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay."
    footer: str | None
    "A small grey line at the end."
    forwarded: bool
    "Show the message as forwarded."
    id: str | None
    "Your own id for this message, made with `messages.new_id`. One is made up when you leave it out."
    important: bool
    "This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`."
    mention_all: bool
    "Mention everyone in the group without listing them."
    mentions: List[Address]
    "People to mention. Write `@` and their number in the text where the name should appear."
    metadata: Any
    "Your own data about this message. It comes back with the message and in its webhooks."
    reply_to: str | None
    "The id of the message this one answers."
    send_at: int | None
    "Unix time in seconds to send the message at. It is sent at once when left out."
    title: str | None
    "A bold line above the text."
    typing_seconds: int | None
    "Show \"typing\" for this many seconds first, or \"recording\" before a voice note. At most 60."
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk."


class _SendQuizRequired(TypedDict):
    correct: str
    "The right answer, written exactly like in `options`."
    options: List[str]
    "The answers people choose from, 2 to 12."
    question: str
    "What you ask."
    to: Destination
    "Phone number with country code, a username such as `@demo`, or the address of a group or channel."


class SendQuiz(_SendQuizRequired, total=False):
    "Send a quiz: a poll with one right answer."

    any_hour: bool
    "Send it at once, also outside the sending hours of this device. For a login code, for example."
    by_person: bool
    "A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone."
    disappearing_seconds: int | None
    "The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay."
    forwarded: bool
    "Show the message as forwarded."
    id: str | None
    "Your own id for this message, made with `messages.new_id`. One is made up when you leave it out."
    important: bool
    "This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`."
    mention_all: bool
    "Mention everyone in the group without listing them."
    mentions: List[Address]
    "People to mention. Write `@` and their number in the text where the name should appear."
    metadata: Any
    "Your own data about this message. It comes back with the message and in its webhooks."
    reply_to: str | None
    "The id of the message this one answers."
    send_at: int | None
    "Unix time in seconds to send the message at. It is sent at once when left out."
    typing_seconds: int | None
    "Show \"typing\" for this many seconds first, or \"recording\" before a voice note. At most 60."
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk."


class _SendRawRequired(TypedDict):
    message: Any
    "Such as `{\"extendedTextMessage\": {\"text\": \"Hello\"}}`. Bytes are base64. It goes out as it is, without mentions or an answer added."
    to: Destination
    "Phone number with country code, a username such as `@demo`, or the address of a group or channel."


class SendRaw(_SendRawRequired, total=False):
    "Send anything WhatsApp can carry, written in the form of WhatsApp's own protocol. `messages.raw` shows the form of a message you have."

    any_hour: bool
    "Send it at once, also outside the sending hours of this device. For a login code, for example."
    by_person: bool
    "A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone."
    disappearing_seconds: int | None
    "The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay."
    forwarded: bool
    "Show the message as forwarded."
    id: str | None
    "Your own id for this message, made with `messages.new_id`. One is made up when you leave it out."
    important: bool
    "This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`."
    mention_all: bool
    "Mention everyone in the group without listing them."
    mentions: List[Address]
    "People to mention. Write `@` and their number in the text where the name should appear."
    metadata: Any
    "Your own data about this message. It comes back with the message and in its webhooks."
    reply_to: str | None
    "The id of the message this one answers."
    send_at: int | None
    "Unix time in seconds to send the message at. It is sent at once when left out."
    typing_seconds: int | None
    "Show \"typing\" for this many seconds first, or \"recording\" before a voice note. At most 60."
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk."


class _SendScheduledCallRequired(TypedDict):
    starts_at: int
    "Unix time in seconds."
    title: str
    "A bold line above the text."
    to: Destination
    "Phone number with country code, a username such as `@demo`, or the address of a group or channel."


class SendScheduledCall(_SendScheduledCallRequired, total=False):
    "Plan a call that people can say yes to. `messages.call_off` takes it back."

    any_hour: bool
    "Send it at once, also outside the sending hours of this device. For a login code, for example."
    by_person: bool
    "A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone."
    canceled: bool
    "Set when it was called off, which `messages.call_off` does."
    disappearing_seconds: int | None
    "The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay."
    forwarded: bool
    "Show the message as forwarded."
    id: str | None
    "Your own id for this message, made with `messages.new_id`. One is made up when you leave it out."
    important: bool
    "This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`."
    mention_all: bool
    "Mention everyone in the group without listing them."
    mentions: List[Address]
    "People to mention. Write `@` and their number in the text where the name should appear."
    metadata: Any
    "Your own data about this message. It comes back with the message and in its webhooks."
    reply_to: str | None
    "The id of the message this one answers."
    send_at: int | None
    "Unix time in seconds to send the message at. It is sent at once when left out."
    typing_seconds: int | None
    "Show \"typing\" for this many seconds first, or \"recording\" before a voice note. At most 60."
    video: bool
    "A call with pictures."
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk."


class _SendStickerRequired(TypedDict):
    file: Media
    to: Destination
    "Phone number with country code, a username such as `@demo`, or the address of a group or channel."


class SendSticker(_SendStickerRequired, total=False):
    "Send a sticker. Images, GIFs and short videos are converted."

    any_hour: bool
    "Send it at once, also outside the sending hours of this device. For a login code, for example."
    by_person: bool
    "A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone."
    disappearing_seconds: int | None
    "The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay."
    forwarded: bool
    "Show the message as forwarded."
    id: str | None
    "Your own id for this message, made with `messages.new_id`. One is made up when you leave it out."
    important: bool
    "This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`."
    mention_all: bool
    "Mention everyone in the group without listing them."
    mentions: List[Address]
    "People to mention. Write `@` and their number in the text where the name should appear."
    metadata: Any
    "Your own data about this message. It comes back with the message and in its webhooks."
    reply_to: str | None
    "The id of the message this one answers."
    send_at: int | None
    "Unix time in seconds to send the message at. It is sent at once when left out."
    typing_seconds: int | None
    "Show \"typing\" for this many seconds first, or \"recording\" before a voice note. At most 60."
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk."


class _SendTemplateRequired(TypedDict):
    language: str
    "The language of the template as Meta writes it, such as `id` or `en_US`."
    name: str
    "The name of the template, from `cloud.templates`."
    to: Destination
    "Phone number with country code, a username such as `@demo`, or the address of a group or channel."


class SendTemplate(_SendTemplateRequired, total=False):
    "Send a template that Meta approved, the only way to write first with a number on the official API. `cloud.templates` lists them."

    any_hour: bool
    "Send it at once, also outside the sending hours of this device. For a login code, for example."
    by_person: bool
    "A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone."
    components: List[Any]
    "What fills the blanks, in Meta's own form: `[{\"type\": \"body\", \"parameters\": [{\"type\": \"text\", \"text\": \"Ben\"}]}]`."
    disappearing_seconds: int | None
    "The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay."
    forwarded: bool
    "Show the message as forwarded."
    id: str | None
    "Your own id for this message, made with `messages.new_id`. One is made up when you leave it out."
    important: bool
    "This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`."
    mention_all: bool
    "Mention everyone in the group without listing them."
    mentions: List[Address]
    "People to mention. Write `@` and their number in the text where the name should appear."
    metadata: Any
    "Your own data about this message. It comes back with the message and in its webhooks."
    reply_to: str | None
    "The id of the message this one answers."
    send_at: int | None
    "Unix time in seconds to send the message at. It is sent at once when left out."
    typing_seconds: int | None
    "Show \"typing\" for this many seconds first, or \"recording\" before a voice note. At most 60."
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk."


class _SendTextRequired(TypedDict):
    text: str
    "The words. `*bold*`, `_italic_`, `~struck~` and `` `code` `` work as in the app."
    to: Destination
    "Phone number with country code, a username such as `@demo`, or the address of a group or channel."


class SendText(_SendTextRequired, total=False):
    "Send a text message to a person, group or channel."

    any_hour: bool
    "Send it at once, also outside the sending hours of this device. For a login code, for example."
    by_person: bool
    "A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone."
    disappearing_seconds: int | None
    "The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay."
    forwarded: bool
    "Show the message as forwarded."
    id: str | None
    "Your own id for this message, made with `messages.new_id`. One is made up when you leave it out."
    important: bool
    "This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`."
    link_preview: bool
    "Show a preview of the first link in the text."
    mention_all: bool
    "Mention everyone in the group without listing them."
    mentions: List[Address]
    "People to mention. Write `@` and their number in the text where the name should appear."
    metadata: Any
    "Your own data about this message. It comes back with the message and in its webhooks."
    reply_to: str | None
    "The id of the message this one answers."
    send_at: int | None
    "Unix time in seconds to send the message at. It is sent at once when left out."
    typing_seconds: int | None
    "Show \"typing\" for this many seconds first, or \"recording\" before a voice note. At most 60."
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk."


class _SendVideoRequired(TypedDict):
    file: Media
    to: Destination
    "Phone number with country code, a username such as `@demo`, or the address of a group or channel."


class SendVideo(_SendVideoRequired, total=False):
    "Send a video."

    any_hour: bool
    "Send it at once, also outside the sending hours of this device. For a login code, for example."
    by_person: bool
    "A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone."
    caption: str | None
    "The words under the file. The marks for bold and italic work here too."
    compress: bool
    "Shrink it to 1280 pixels first, like the phone app does."
    disappearing_seconds: int | None
    "The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay."
    forwarded: bool
    "Show the message as forwarded."
    id: str | None
    "Your own id for this message, made with `messages.new_id`. One is made up when you leave it out."
    important: bool
    "This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`."
    mention_all: bool
    "Mention everyone in the group without listing them."
    mentions: List[Address]
    "People to mention. Write `@` and their number in the text where the name should appear."
    metadata: Any
    "Your own data about this message. It comes back with the message and in its webhooks."
    reply_to: str | None
    "The id of the message this one answers."
    send_at: int | None
    "Unix time in seconds to send the message at. It is sent at once when left out."
    typing_seconds: int | None
    "Show \"typing\" for this many seconds first, or \"recording\" before a voice note. At most 60."
    view_once: bool
    "It opens once and is gone."
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk."


class _SendVideoNoteRequired(TypedDict):
    file: Media
    to: Destination
    "Phone number with country code, a username such as `@demo`, or the address of a group or channel."


class SendVideoNote(_SendVideoNoteRequired, total=False):
    "Send a round video note."

    any_hour: bool
    "Send it at once, also outside the sending hours of this device. For a login code, for example."
    by_person: bool
    "A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone."
    disappearing_seconds: int | None
    "The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay."
    forwarded: bool
    "Show the message as forwarded."
    id: str | None
    "Your own id for this message, made with `messages.new_id`. One is made up when you leave it out."
    important: bool
    "This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`."
    mention_all: bool
    "Mention everyone in the group without listing them."
    mentions: List[Address]
    "People to mention. Write `@` and their number in the text where the name should appear."
    metadata: Any
    "Your own data about this message. It comes back with the message and in its webhooks."
    reply_to: str | None
    "The id of the message this one answers."
    send_at: int | None
    "Unix time in seconds to send the message at. It is sent at once when left out."
    typing_seconds: int | None
    "Show \"typing\" for this many seconds first, or \"recording\" before a voice note. At most 60."
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk."


class _SendVoiceRequired(TypedDict):
    file: Media
    to: Destination
    "Phone number with country code, a username such as `@demo`, or the address of a group or channel."


class SendVoice(_SendVoiceRequired, total=False):
    "Send a voice note. Any audio file is converted."

    any_hour: bool
    "Send it at once, also outside the sending hours of this device. For a login code, for example."
    by_person: bool
    "A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone."
    disappearing_seconds: int | None
    "The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay."
    forwarded: bool
    "Show the message as forwarded."
    id: str | None
    "Your own id for this message, made with `messages.new_id`. One is made up when you leave it out."
    important: bool
    "This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`."
    mention_all: bool
    "Mention everyone in the group without listing them."
    mentions: List[Address]
    "People to mention. Write `@` and their number in the text where the name should appear."
    metadata: Any
    "Your own data about this message. It comes back with the message and in its webhooks."
    reply_to: str | None
    "The id of the message this one answers."
    send_at: int | None
    "Unix time in seconds to send the message at. It is sent at once when left out."
    typing_seconds: int | None
    "Show \"typing\" for this many seconds first, or \"recording\" before a voice note. At most 60."
    view_once: bool
    "It opens once and is gone."
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk."


class Sent(TypedDict):
    "The message that WhatsApp accepted."

    id: str


class ServerInfo(TypedDict):
    arch: str
    "The kind of processor, such as `x86_64`, `aarch64` or `arm`."
    can_convert: bool
    "Whether sound and video can be converted here, which needs ffmpeg. Pictures always can."
    can_speak: bool
    "Whether a speech server is set, for `speech.say` and for writing down what people say."
    can_update: bool
    "Whether `server.update` works here. It needs Linux on a 64-bit Intel, AMD or ARM processor or on 32-bit ARM."
    https_address: str | None
    "The address with a certificate of its own, from `WAVEPOST_HTTPS`, once that works."
    max_file_bytes: int
    "The largest file it takes, in bytes."
    new_chats_per_day: int | None
    "The same for a day. Nothing means that it grows with the age of the number: 20 on the first day, 400 after two weeks, no limit after a month. 0 means no limit."
    new_chats_per_minute: int
    "How many people a number may write to for the first time in a minute, when its own settings do not say it."
    os: str
    update: Release | None
    "A newer version, when one is out."
    update_checked_at: int | None
    "When the newest version was looked up, which happens once a day. Nothing when that is turned off, or nobody answered yet."
    update_failed: Failed | None
    "The last update that did not come up, after which the version before went on."
    version: str
    whatsapp_web_version: str
    "The version of WhatsApp Web that this one was made for. It follows newer ones by itself."


class ServicePractice(TypedDict):
    "Lives in the gateway itself and shows what a bot can do. It needs no address and no key."

    type: Literal["practice"]


class _ServiceHttpRequired(TypedDict):
    type: Literal["http"]
    url: str


class ServiceHttp(_ServiceHttpRequired, total=False):
    "Your own program. It gets a POST with the message as JSON, and answers with a text, or with JSON such as `{\"text\": \"Hello\"}` or `{\"messages\": [...]}` with any kind of message in it."

    headers: Dict[str, str]
    key: str | None
    "Sent as `Authorization: Bearer`. Never shown again."


class _ServiceN8nRequired(TypedDict):
    type: Literal["n8n"]
    url: str


class ServiceN8n(_ServiceN8nRequired, total=False):
    "A workflow of n8n: the address of its Chat Trigger or of a Webhook node."

    key: str | None
    "The password for basic authentication, or a bearer token when there is no `user`. Never shown again."
    user: str | None
    "For basic authentication."


class ServiceTypebot(TypedDict):
    "A flow of Typebot."

    type: Literal["typebot"]
    typebot: str
    "The public name of the flow: the last part of its address."
    url: str
    "Where the viewer of Typebot is, such as `https://typebot.io` or `https://bot.example.com`."


class _ServiceDifyRequired(TypedDict):
    type: Literal["dify"]
    url: str
    "Such as `https://api.dify.ai/v1`."


class ServiceDify(_ServiceDifyRequired, total=False):
    "An app of Dify."

    app: DifyApp
    input: str | None
    "The input of a workflow or completion app that takes the message. `query` when left out."
    key: str | None
    "The API key of the app. Never shown again."
    output: str | None
    "The output of a workflow that holds the answer. Its first text when left out."


class _ServiceFlowiseRequired(TypedDict):
    type: Literal["flowise"]
    url: str
    "The address of the prediction: `https://…/api/v1/prediction/…`."


class ServiceFlowise(_ServiceFlowiseRequired, total=False):
    "A chatflow or agentflow of Flowise."

    key: str | None


class _ServiceOpenaiRequired(TypedDict):
    type: Literal["openai"]


class ServiceOpenai(_ServiceOpenaiRequired, total=False):
    "OpenAI, and every server that speaks like it: Azure, Gemini, Groq, Mistral, DeepSeek, OpenRouter, Ollama, vLLM, LM Studio."

    api: OpenaiApi
    instructions: str
    "Who the bot is and what it knows. Places such as `{{name}}` are filled in."
    key: str | None
    may_call_person: bool
    "Let the bot hand the chat to a person by itself."
    model: str
    more: Dict[str, Any]
    "Sent along with each request, such as `{\"temperature\": 0.3}` or a saved `prompt`."
    remember: int | None
    "How many earlier messages of the conversation it reads each time. 20 when left out."
    tools: List[Tool]
    "What the bot may ask your programs while it thinks of an answer."
    url: str | None
    "`https://api.openai.com/v1` when left out."


class _ServiceLangflowRequired(TypedDict):
    type: Literal["langflow"]
    url: str
    "The address of the run: `https://…/api/v1/run/…`."


class ServiceLangflow(_ServiceLangflowRequired, total=False):
    "A flow of Langflow."

    key: str | None


class _ServiceA2aRequired(TypedDict):
    type: Literal["a2a"]
    url: str


class ServiceA2a(_ServiceA2aRequired, total=False):
    "An agent that speaks the Agent2Agent protocol (A2A), such as one of Evo AI."

    key: str | None
    "Sent as `x-api-key` and as a bearer token. Never shown again."


class _ServiceDialogflowRequired(TypedDict):
    type: Literal["dialogflow"]


class ServiceDialogflow(_ServiceDialogflowRequired, total=False):
    "An agent of Dialogflow, ES or CX."

    agent: str | None
    "For CX: `projects/…/locations/…/agents/…`. Leave it out for ES."
    key: str | None
    "The key file of a service account, as text. Never shown again."
    language: str | None
    "Such as `en` or `id`. `en` when left out."
    url: str | None
    "Another address of the API."


class _ServiceVoiceflowRequired(TypedDict):
    type: Literal["voiceflow"]


class ServiceVoiceflow(_ServiceVoiceflowRequired, total=False):
    "An agent of Voiceflow."

    key: str | None
    url: str | None
    version: str | None
    "`production` when left out."


class ServiceBotpress(TypedDict):
    "A bot of Botpress, through its Chat integration."

    type: Literal["botpress"]
    url: str
    "The webhook address of the Chat integration: `https://chat.botpress.cloud/…`."


class _ServiceRasaRequired(TypedDict):
    type: Literal["rasa"]
    url: str
    "Such as `https://rasa.example.com`."


class ServiceRasa(_ServiceRasaRequired, total=False):
    "A bot of Rasa, through its REST channel."

    key: str | None
    "The token of the server, when it has one."


class _ServiceDirectLineRequired(TypedDict):
    type: Literal["direct_line"]


class ServiceDirectLine(_ServiceDirectLineRequired, total=False):
    "A bot of the Microsoft Bot Framework or Copilot Studio, through Direct Line."

    key: str | None
    "The secret of the Direct Line channel. Never shown again."
    url: str | None


Service: TypeAlias = Union["ServicePractice", "ServiceHttp", "ServiceN8n", "ServiceTypebot", "ServiceDify", "ServiceFlowise", "ServiceOpenai", "ServiceLangflow", "ServiceA2a", "ServiceDialogflow", "ServiceVoiceflow", "ServiceBotpress", "ServiceRasa", "ServiceDirectLine"]
"The program that answers. `type` says which one."


class ServiceAnswerPractice(TypedDict):
    "Lives in the gateway itself and shows what a bot can do. It needs no address and no key."

    type: Literal["practice"]


class ServiceAnswerHttp(TypedDict):
    "Your own program. It gets a POST with the message as JSON, and answers with a text, or with JSON such as `{\"text\": \"Hello\"}` or `{\"messages\": [...]}` with any kind of message in it."

    headers: Dict[str, str]
    key: str | None
    "Sent as `Authorization: Bearer`. Never shown again."
    type: Literal["http"]
    url: str


class ServiceAnswerN8n(TypedDict):
    "A workflow of n8n: the address of its Chat Trigger or of a Webhook node."

    key: str | None
    "The password for basic authentication, or a bearer token when there is no `user`. Never shown again."
    type: Literal["n8n"]
    url: str
    user: str | None
    "For basic authentication."


class ServiceAnswerTypebot(TypedDict):
    "A flow of Typebot."

    type: Literal["typebot"]
    typebot: str
    "The public name of the flow: the last part of its address."
    url: str
    "Where the viewer of Typebot is, such as `https://typebot.io` or `https://bot.example.com`."


class ServiceAnswerDify(TypedDict):
    "An app of Dify."

    app: DifyApp
    input: str | None
    "The input of a workflow or completion app that takes the message. `query` when left out."
    key: str | None
    "The API key of the app. Never shown again."
    output: str | None
    "The output of a workflow that holds the answer. Its first text when left out."
    type: Literal["dify"]
    url: str
    "Such as `https://api.dify.ai/v1`."


class ServiceAnswerFlowise(TypedDict):
    "A chatflow or agentflow of Flowise."

    key: str | None
    type: Literal["flowise"]
    url: str
    "The address of the prediction: `https://…/api/v1/prediction/…`."


class ServiceAnswerOpenai(TypedDict):
    "OpenAI, and every server that speaks like it: Azure, Gemini, Groq, Mistral, DeepSeek, OpenRouter, Ollama, vLLM, LM Studio."

    api: OpenaiApi
    instructions: str
    "Who the bot is and what it knows. Places such as `{{name}}` are filled in."
    key: str | None
    may_call_person: bool
    "Let the bot hand the chat to a person by itself."
    model: str
    more: Dict[str, Any]
    "Sent along with each request, such as `{\"temperature\": 0.3}` or a saved `prompt`."
    remember: int | None
    "How many earlier messages of the conversation it reads each time. 20 when left out."
    tools: List[ToolAnswer]
    "What the bot may ask your programs while it thinks of an answer."
    type: Literal["openai"]
    url: str | None
    "`https://api.openai.com/v1` when left out."


class ServiceAnswerLangflow(TypedDict):
    "A flow of Langflow."

    key: str | None
    type: Literal["langflow"]
    url: str
    "The address of the run: `https://…/api/v1/run/…`."


class ServiceAnswerA2a(TypedDict):
    "An agent that speaks the Agent2Agent protocol (A2A), such as one of Evo AI."

    key: str | None
    "Sent as `x-api-key` and as a bearer token. Never shown again."
    type: Literal["a2a"]
    url: str


class ServiceAnswerDialogflow(TypedDict):
    "An agent of Dialogflow, ES or CX."

    agent: str | None
    "For CX: `projects/…/locations/…/agents/…`. Leave it out for ES."
    key: str | None
    "The key file of a service account, as text. Never shown again."
    language: str | None
    "Such as `en` or `id`. `en` when left out."
    type: Literal["dialogflow"]
    url: str | None
    "Another address of the API."


class ServiceAnswerVoiceflow(TypedDict):
    "An agent of Voiceflow."

    key: str | None
    type: Literal["voiceflow"]
    url: str | None
    version: str | None
    "`production` when left out."


class ServiceAnswerBotpress(TypedDict):
    "A bot of Botpress, through its Chat integration."

    type: Literal["botpress"]
    url: str
    "The webhook address of the Chat integration: `https://chat.botpress.cloud/…`."


class ServiceAnswerRasa(TypedDict):
    "A bot of Rasa, through its REST channel."

    key: str | None
    "The token of the server, when it has one."
    type: Literal["rasa"]
    url: str
    "Such as `https://rasa.example.com`."


class ServiceAnswerDirectLine(TypedDict):
    "A bot of the Microsoft Bot Framework or Copilot Studio, through Direct Line."

    key: str | None
    "The secret of the Direct Line channel. Never shown again."
    type: Literal["direct_line"]
    url: str | None


ServiceAnswer: TypeAlias = Union["ServiceAnswerPractice", "ServiceAnswerHttp", "ServiceAnswerN8n", "ServiceAnswerTypebot", "ServiceAnswerDify", "ServiceAnswerFlowise", "ServiceAnswerOpenai", "ServiceAnswerLangflow", "ServiceAnswerA2a", "ServiceAnswerDialogflow", "ServiceAnswerVoiceflow", "ServiceAnswerBotpress", "ServiceAnswerRasa", "ServiceAnswerDirectLine"]
"The program that answers. `type` says which one."


class SetProxy(TypedDict, total=False):
    proxy: str | None
    "Such as `socks5://user:password@host:1080`. Also http and https. Nothing removes it, and the number goes through one of the shared list again. `direct` goes without any proxy, whatever the list holds."


class Several(TypedDict, total=False):
    devices: List[str] | None
    "The ids. Leave it out for every device that this key may use."


class SheetScript(TypedDict):
    script: str
    "The text to paste under Extensions, Apps Script in the sheet."
    secret: str
    "For the field `secret` of the webhook with the form `google_sheets`."


class SheetTab(TypedDict):
    "A tab of a connected Google Sheet. Its first line names the columns, and one of them is `phone`."

    tab: str
    "The name of the tab."
    webhook: str
    "The id of the webhook with the form `google_sheets`."


class _SignUpRequired(TypedDict):
    app_id: str
    "The id of your app at Meta."
    app_secret: str
    "The secret of your app at Meta."
    code: str
    "The code that the sign-up window of Meta gave to your page. It works for 30 seconds."


class SignUp(_SignUpRequired, total=False):
    server: str | None
    "Another address for Meta's API, for a proxy of your own or for tests."


Silent: TypeAlias = Union["Literal[\"words\"]", "Literal[\"hours\"]"]
"Why a bot leaves a message alone."


Sound: TypeAlias = Union["Literal[\"silence\"]", "Literal[\"tone\"]", "Literal[\"client\"]"]
"What the other side hears from the first second."


class _StartRequired(TypedDict):
    to: Address


class Start(_StartRequired, total=False):
    hang_up_after: bool
    "Hang up when the file is over."
    play: Media | None
    "A sound file that plays once the call is answered, at most 10 minutes."
    record_with_consent: bool
    "Record both sides from the answer on. Set it only when everyone on the call agreed."
    say: str | None
    "Words to speak once the call is answered, instead of a file. They need a speech server in the settings."
    sound: Sound
    video: bool
    "Pictures need a client on both sockets, so `sound` must be `client`."
    voice: str | None
    "The voice for `say`, one of `speech.voices`."


State: TypeAlias = Union["Literal[\"ended\"]", "Literal[\"calling\"]", "Literal[\"ringing\"]", "Literal[\"connecting\"]", "Literal[\"active\"]"]


class _StatsRequired(TypedDict):
    busiest: List[Busy]
    "The chats with the most messages."
    chats: int
    "Chats with at least one message in this time."
    failed: int
    "Of those that were to be sent."
    hours: List[int]
    "All messages by hour of the day, 24 numbers that begin at midnight."
    kinds: Dict[str, int]
    "How many of each kind, such as `text` or `image`."
    received: int
    sent: int
    since: int
    "Unix seconds."
    times: List[Period]
    "Every day or hour of the time, the oldest first, also those without a message."


class Stats(_StatsRequired, total=False):
    writers: List[Busy]
    "For one group: who wrote most."


class _StatusFileRequired(TypedDict):
    file: Media


class StatusFile(_StatusFileRequired, total=False):
    audience: List[Address]
    "Who can see it. Everyone in the address book when left out."
    caption: str | None
    "The words under the file. The marks for bold and italic work here too."
    group: Address | None
    "Post it in the status of this group. Its members see it, and `audience` stays empty."
    reshare: bool
    "Let the people who see it share it further."
    send_at: int | None
    "Unix time in seconds to post it at. It is posted at once when left out."
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer."


class _StatusTextRequired(TypedDict):
    text: str
    "The words of the status."


class StatusText(_StatusTextRequired, total=False):
    audience: List[Address]
    "Who can see it. Everyone in the address book when left out."
    background: str | None
    "The colour behind the text, such as `#1F7A5C`."
    color: str | None
    "The colour of the text. White when left out."
    font: Font
    "The letters of the status."
    group: Address | None
    "Post it in the status of this group. Its members see it, and `audience` stays empty."
    link_preview: bool
    "Show the page behind the first link in the text, with its picture."
    reshare: bool
    "Let the people who see it share it further."
    send_at: int | None
    "Unix time in seconds to post it at. It is posted at once when left out."
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer."


class _StatusVoiceRequired(TypedDict):
    file: Media


class StatusVoice(_StatusVoiceRequired, total=False):
    audience: List[Address]
    "Who can hear it. Everyone in the address book when left out."
    group: Address | None
    "Post it in the status of this group. Its members see it, and `audience` stays empty."
    reshare: bool
    "Let the people who see it share it further."
    send_at: int | None
    "Unix time in seconds to post it at. It is posted at once when left out."
    wait_seconds: int
    "Wait up to this many seconds for WhatsApp's answer."


class _StepRequired(TypedDict):
    after_ms: int
    "Milliseconds since the message came in."
    at: int
    state: str
    "`queued`, `sending`, `accepted`, `delivered`, `read` or `failed`."


class Step(_StepRequired, total=False):
    why: str | None
    "Why it waits or failed."


class Step2Message(TypedDict):
    content: ContentAnswer
    type: Literal["message"]


class Step2Wait(TypedDict):
    seconds: float
    type: Literal["wait"]


class Step2Person(TypedDict):
    "The bot calls a person and is quiet from here on."

    type: Literal["person"]


class Step2End(TypedDict):
    "The conversation ends here."

    type: Literal["end"]


Step2: TypeAlias = Union["Step2Message", "Step2Wait", "Step2Person", "Step2End"]
"One step of an answer, as the person will see it."


class Stored(TypedDict):
    id: str
    "Use it as `{\"id\": ...}` wherever an operation takes a file."
    mime: str
    size: int


class Story(TypedDict):
    message: Message
    next: str
    "What you can do now, in words."
    steps: List[Step]
    webhooks: List[Delivery]
    "What your webhooks were told about it, newest first."


class Style(TypedDict):
    "How the text of a status update looks. Colours are 0xAARRGGBB."

    background: int
    color: int
    font: Font


class _SwitchedRequired(TypedDict):
    id: str
    ok: bool


class Switched(_SwitchedRequired, total=False):
    error: str | None


class SystemMetrics(TypedDict):
    container_memory_bytes: int | None
    "Only inside a container."
    container_memory_limit_bytes: int | None
    cpu_seconds: float
    "Processor time used since the start."
    disk_free_bytes: int
    disk_total_bytes: int
    files: int
    "How many files of messages are on this disk."
    folders: Dict[str, int]
    "The size of `database`, `sessions` and `media`, at most a minute old."
    memory_bytes: int
    threads: int


class Tag(TypedDict):
    "One tag and the devices that carry it."

    devices: List[str]
    tag: str


class Talk(TypedDict):
    "Where a bot and one chat stand."

    bot: str | None
    "The bot that answers. Empty when none does and the chat is only paused."
    bot_name: str | None
    chat: str
    choices: List[str]
    "The answers the bot waits for, when it gave some to pick from."
    conversation: str
    "Names this conversation towards the program. The next one gets another."
    last_at: int
    name: str | None
    "The name of the person or group, when one is known."
    paused: bool
    paused_by: str | None
    "`person` when your side wrote, `request` for the API, `word` for a word, `bot` when the bot called a person, `ended` for the time between two conversations, `too_many` when two robots seem to talk."
    paused_until: int | None
    "When the pause ends, in unix seconds. Empty when it lasts until somebody ends it."
    started_at: int
    variables: Dict[str, Any]


class Tally(TypedDict):
    count: int
    option: str
    voters: List[str]


class Template(TypedDict):
    content: ContentAnswer
    id: str
    updated_at: int
    variables: List[str]
    "The names to fill in."


class Tested(TypedDict):
    delivery: int | None
    "Its place in the list of deliveries."
    error: str | None
    ok: bool
    status: int | None
    took_ms: int


ToAll: TypeAlias = Union["Literal[\"archive\", \"delete\", \"read\"]", "Literal[\"clear\"]"]


class _ToolRequired(TypedDict):
    description: str
    "When to use it, for the bot."
    name: str
    "Letters, digits and `_`, such as `find_order`."
    url: str
    "Gets a POST with what the bot filled in and who is writing. Its answer goes to the bot."


class Tool(_ToolRequired, total=False):
    "A question the bot may ask one of your programs."

    headers: Dict[str, str]
    parameters: Dict[str, Any]
    "JSON Schema of what the bot has to fill in."


class ToolAnswer(TypedDict):
    "A question the bot may ask one of your programs."

    description: str
    "When to use it, for the bot."
    headers: Dict[str, str]
    name: str
    "Letters, digits and `_`, such as `find_order`."
    parameters: Dict[str, Any]
    "JSON Schema of what the bot has to fill in."
    url: str
    "Gets a POST with what the bot filled in and who is writing. Its answer goes to the bot."


class _TrialRequired(TypedDict):
    text: str
    "What somebody would write."


class Trial(_TrialRequired, total=False):
    "A message to try the rules with."

    group: bool
    "As if it was written in a group."


class Tried(TypedDict):
    "What one rule does with the message of a trial."

    fits: bool
    id: str
    name: str
    reply: ContentAnswer | None
    "What would go out."
    why: str | None
    "Why it stays quiet."


class _Tried2Required(TypedDict):
    conversation: str
    "Send it with the next text to go on with this conversation."
    steps: List[Step2]
    took_ms: int


class Tried2(_Tried2Required, total=False):
    "What a bot answered to a test."

    silent: Silent | None
    "Set when the bot would leave such a message alone, and why. Nothing was asked then. Send `anyway` to ask."


class Try(TypedDict):
    "One attempt to hand an event over. Without an error the receiver took it."

    at: int
    "When it began, in Unix seconds."
    error: str | None
    status: int | None
    "Nothing when no answer came, and for a queue server, which knows no status codes."
    took_ms: int


class TryCode(TypedDict):
    code: str
    "What the person typed. Spaces do not matter."
    to: Address
    "The phone number the code went to."


class _UnlinkedRequired(TypedDict):
    ok: bool
    still_on_phone: bool
    "WhatsApp did not confirm the goodbye, because the device was offline for example. The phone goes on listing it."


class Unlinked(_UnlinkedRequired, total=False):
    todo: str | None


class Unused(TypedDict):
    "A number nobody used for a while."

    id: str
    jid: str | None
    last_used_at: int
    "The time of its last message, or when it was added."


class Upload(TypedDict):
    file: Media


class VerifyCode(TypedDict):
    code: str
    "The digits that came by SMS or by voice."


class Voice(TypedDict):
    gender: str | None
    id: str
    "What to give as `voice`."
    language: str | None
    "Such as `id-ID`."
    name: str | None


class Waiting(TypedDict):
    "A message that waits for a person."

    key: str
    "The name of the key that wants to send it. Empty when the key is gone."
    message: Message


class _WebhookRequired(TypedDict):
    accept_invalid_certificate: bool
    "Accept a certificate that cannot be verified. Only for a receiver on your own network."
    chats: List[Address]
    "Only events of these chats. Empty means every chat."
    collect_seconds: int
    "Wait this many seconds after a message for more of the same chat, and give them in one event. Its `payload` is the first message, and `payload.messages` holds all of them. After a minute the event goes out in any case."
    created_at: int
    device: str | None
    "Nothing means every device."
    embed_files_mb: int
    "Put the file of a message into its event as base64 when it is at most this many megabytes. Zero puts in none."
    embed_raw: bool
    "Put the message as WhatsApp sent it into its event as `payload.raw`, in the same JSON that `messages.raw` gives, where bytes are base64. Missing when `messages.raw` has nothing for it either."
    event_in_address: bool
    "Put the name of the event behind the address, such as `/messages-upsert`. Only with the form of Evolution API."
    events: List[str]
    "Event names, or `message.*` for a group of them. Empty means every event but `message.sent`, so that a bot that answers everything never answers itself."
    form: Form
    "Whose form the events have. With `evolution_api` a receiver that was written for Evolution API goes on without a change, and `events` takes its names, such as `MESSAGES_UPSERT`. With `waha` the same goes for WAHA and names such as `message.any`, with `openwa` for OpenWA and names such as `message.received`, and with `wuzapi` or `wuzapi_json` for WuzAPI and names such as `ReadReceipt`. With `google_sheets` every message that came or went is a row in your Google Sheet: `url` is the address of the script in it and `secret` the key in that script."
    has_secret: bool
    headers: Dict[str, str]
    "Extra headers for the receiver, such as an authorization."
    id: str
    kinds: List[str]
    "Only messages of these kinds, such as `text` or `image`. Empty means every kind. Other events are not affected."
    once: bool
    "Take one event and no more, for a program that asks something and waits for the answer. The webhook is gone when that event was delivered or given up."
    pause_after_failures: int
    "Pause this webhook by itself when this many events in a row could not be delivered. Zero never does. What comes meanwhile waits for up to a week, and one event is tried again at least every five minutes. When it is taken, all go on in their order. Saving the webhook, for example with `paused: false`, lets them go on at once."
    paused: bool
    retries: int | None
    "How many times an event is sent again when the receiver does not take it. Zero means one try and no more. Left out, it is ten times within about a day."
    retry_same_wait: bool
    "Wait equally long before every new try: `retry_wait_seconds`, or five seconds without it."
    retry_wait_seconds: int | None
    "Seconds before the second try. Each later wait is twice as long as the one before, up to eight hours. Left out, the waits go from five seconds to eight hours."
    secret: str | None
    "Signs every request. The server's own secret is used when you leave it out."
    skip_channels: bool
    skip_direct: bool
    "Leave out chats with one person."
    skip_groups: bool
    skip_own: bool
    "Leave out what this number sent itself."
    skip_statuses: bool
    until: int | None
    "Gone after this moment, in Unix seconds."
    url: str
    "Where to send the events. Several addresses are separated by commas. A queue server can stand here too: `amqp://user:password@host/vhost?queue=name` for RabbitMQ, `nats://host/subject`, `kafka://host/topic`, `sqs://key:secret@sqs.region.amazonaws.com/account/queue` or `pusher://key:secret@host/app`. Its password is shown as `***`, and stays as it is when you save it that way."


class Webhook(_WebhookRequired, total=False):
    "What a webhook wants. Kept as JSON, so a new filter needs no change of the table."

    from_environment: bool
    "Set by `WAVEPOST_WEBHOOK`, so it is changed there. It hears every device that has no webhook of its own."
    last: Last | None
    "How the newest call that was tried went."
    paused_by_failures: Pause | None
    "Set while it pauses by itself, see `pause_after_failures`."


class WebhookMetrics(TypedDict):
    delivered: int
    refused: int
    "Attempts that the receiver did not accept. Most of them succeed later."
    waiting: int


class WhatsAppBot(TypedDict):
    id: str
    "Its address, to write to it."
    name: str | None
    persona: str
    section: str | None
    "The heading it stands under in the app."


class WhatsAppNode(TypedDict):
    "Send a piece of WhatsApp's own protocol. For an `iq` the answer comes back."

    node: Node


class _WhatsAppQueryRequired(TypedDict):
    document: str
    "The number of the document, such as `9926858900719341`."


class WhatsAppQuery(_WhatsAppQueryRequired, total=False):
    "Ask WhatsApp a question by the number of its document, or change something with it."

    name: str | None
    "What the document is called."
    variables: Any
    "What the document asks for, as JSON."


Where: TypeAlias = Literal["direct", "groups", "everywhere"]


class Whole(TypedDict):
    id: str
    message: Any
    "The message in WhatsApp's own form, with its names for every field. Bytes are base64."


class Wish(TypedDict, total=False):
    "What a webhook wants. Kept as JSON, so a new filter needs no change of the table."

    accept_invalid_certificate: bool
    "Accept a certificate that cannot be verified. Only for a receiver on your own network."
    chats: List[Address]
    "Only events of these chats. Empty means every chat."
    collect_seconds: int
    "Wait this many seconds after a message for more of the same chat, and give them in one event. Its `payload` is the first message, and `payload.messages` holds all of them. After a minute the event goes out in any case."
    embed_files_mb: int
    "Put the file of a message into its event as base64 when it is at most this many megabytes. Zero puts in none."
    embed_raw: bool
    "Put the message as WhatsApp sent it into its event as `payload.raw`, in the same JSON that `messages.raw` gives, where bytes are base64. Missing when `messages.raw` has nothing for it either."
    event_in_address: bool
    "Put the name of the event behind the address, such as `/messages-upsert`. Only with the form of Evolution API."
    events: List[str]
    "Event names, or `message.*` for a group of them. Empty means every event but `message.sent`, so that a bot that answers everything never answers itself."
    form: Form
    "Whose form the events have. With `evolution_api` a receiver that was written for Evolution API goes on without a change, and `events` takes its names, such as `MESSAGES_UPSERT`. With `waha` the same goes for WAHA and names such as `message.any`, with `openwa` for OpenWA and names such as `message.received`, and with `wuzapi` or `wuzapi_json` for WuzAPI and names such as `ReadReceipt`. With `google_sheets` every message that came or went is a row in your Google Sheet: `url` is the address of the script in it and `secret` the key in that script."
    headers: Dict[str, str]
    "Extra headers for the receiver, such as an authorization."
    kinds: List[str]
    "Only messages of these kinds, such as `text` or `image`. Empty means every kind. Other events are not affected."
    once: bool
    "Take one event and no more, for a program that asks something and waits for the answer. The webhook is gone when that event was delivered or given up."
    pause_after_failures: int
    "Pause this webhook by itself when this many events in a row could not be delivered. Zero never does. What comes meanwhile waits for up to a week, and one event is tried again at least every five minutes. When it is taken, all go on in their order. Saving the webhook, for example with `paused: false`, lets them go on at once."
    paused: bool
    retries: int | None
    "How many times an event is sent again when the receiver does not take it. Zero means one try and no more. Left out, it is ten times within about a day."
    retry_same_wait: bool
    "Wait equally long before every new try: `retry_wait_seconds`, or five seconds without it."
    retry_wait_seconds: int | None
    "Seconds before the second try. Each later wait is twice as long as the one before, up to eight hours. Left out, the waits go from five seconds to eight hours."
    secret: str | None
    "Signs every request. The server's own secret is used when you leave it out."
    skip_channels: bool
    skip_direct: bool
    "Leave out chats with one person."
    skip_groups: bool
    skip_own: bool
    "Leave out what this number sent itself."
    skip_statuses: bool
    until: int | None
    "Gone after this moment, in Unix seconds."
    url: str
    "Where to send the events. Several addresses are separated by commas. A queue server can stand here too: `amqp://user:password@host/vhost?queue=name` for RabbitMQ, `nats://host/subject`, `kafka://host/topic`, `sqs://key:secret@sqs.region.amazonaws.com/account/queue` or `pusher://key:secret@host/app`. Its password is shown as `***`, and stays as it is when you save it that way."


Wish2 = TypedDict("Wish2", {"chats": "Where", "cooldown_seconds": "int | None", "first_only": "bool", "follow_up": "str | None", "forward_to": "Address | None", "from": "List[Address]", "go_on": "bool", "hours": "Hours | None", "kinds": "List[str]", "label": "str | None", "mark_read": "bool", "match": "Match", "most_answers_per_hour": "int | None", "name": "str", "paused": "bool", "quote": "bool", "react": "str | None", "reply": "Content | None", "typing_seconds": "int", "words": "List[str]"}, total=False)


Wish3 = TypedDict("Wish3", {"chats": "Where", "choices": "Choices", "collect_seconds": "int", "end_mark": "str | None", "ends_after_minutes": "int", "except": "List[Address]", "gateway_url": "str | None", "goodbye": "str | None", "hours": "Hours | None", "listen": "Listen | None", "match": "Match", "most_answers_per_hour": "int", "name": "str", "nudge": "Nudge | None", "on_failure": "str | None", "only": "List[Address]", "only_when_named": "bool", "only_when_they_start": "bool", "pause_words": "List[str]", "paused": "bool", "person_mark": "str | None", "person_words": "List[str]", "quiet_minutes_after_person": "int", "reactions": "bool", "restart_after_minutes": "int", "resume_words": "List[str]", "service": "Service", "split": "bool", "stop_words": "List[str]", "typing": "bool", "typing_seconds": "int", "variables": "Dict[str, Any]", "words": "List[str]"}, total=False)


class WithSource(TypedDict):
    "What a plugin says about itself."

    about: str
    created_at: int
    device: str | None
    "The only device it hears and uses. Nothing for all of them."
    events: List[str]
    "The events it hears, with `message.*` for a group of them."
    fields: List[PluginField]
    id: str
    last_error: str | None
    "Why its last run failed. Nothing once a run ends well again, or after its settings changed."
    last_error_at: int | None
    last_sent_at: int | None
    name: str
    paused: bool
    paused_because: str | None
    "Why WavePost paused it. Nothing when you did."
    permissions: List[Scope]
    "What it may do."
    secrets: List[str]
    "The secrets that are filled in, by name."
    sent: int
    "How many messages it has sent since it was installed."
    settings: Dict[str, Any]
    "Without the secrets."
    sha256: str
    "Of its source."
    source: str
    updated_at: int
    version: str
    waits_for: List[str]
    "The settings that have to be filled in before it does anything."


class Words(TypedDict):
    text: str


class BlastCompletedPayload(TypedDict):
    id: str
    "The campaign"


class _BlastCompletedEventRequired(TypedDict):
    id: int | None
    event: Literal["blast.completed"]
    device: str
    at: int
    data: BlastCompletedPayload


class BlastCompletedEvent(_BlastCompletedEventRequired, total=False):
    "The campaign has finished. No message is waiting for WhatsApp to answer. Check the recipient counts for failures or skipped entries."

    ids: List[str]


class _BlastCompletedWebhookRequired(TypedDict):
    event: Literal["blast.completed"]
    device_id: str
    timestamp: str
    payload: BlastCompletedPayload


class BlastCompletedWebhook(_BlastCompletedWebhookRequired, total=False):
    "The campaign has finished. No message is waiting for WhatsApp to answer. Check the recipient counts for failures or skipped entries."

    device_jid: str


class BlastPausedPayload(TypedDict):
    id: str
    "The campaign"
    reason: str
    "Why"


class _BlastPausedEventRequired(TypedDict):
    id: int | None
    event: Literal["blast.paused"]
    device: str
    at: int
    data: BlastPausedPayload


class BlastPausedEvent(_BlastPausedEventRequired, total=False):
    "A campaign stopped by itself."

    ids: List[str]


class _BlastPausedWebhookRequired(TypedDict):
    event: Literal["blast.paused"]
    device_id: str
    timestamp: str
    payload: BlastPausedPayload


class BlastPausedWebhook(_BlastPausedWebhookRequired, total=False):
    "A campaign stopped by itself."

    device_jid: str


class BotEndedPayload(TypedDict):
    bot: str
    "The id of the bot"
    bot_name: str
    "Its name"
    chat_id: str
    "The chat"
    conversation: str
    "The id of this talk"
    reason: str
    "Why, such as `word`, `silence` or `request`"


class _BotEndedEventRequired(TypedDict):
    id: int | None
    event: Literal["bot.ended"]
    device: str
    at: int
    data: BotEndedPayload


class BotEndedEvent(_BotEndedEventRequired, total=False):
    "A talk with a bot is over."

    ids: List[str]


class _BotEndedWebhookRequired(TypedDict):
    event: Literal["bot.ended"]
    device_id: str
    timestamp: str
    payload: BotEndedPayload


class BotEndedWebhook(_BotEndedWebhookRequired, total=False):
    "A talk with a bot is over."

    device_jid: str


class BotFailedPayload(TypedDict):
    bot: str
    "The id of the bot"
    bot_name: str
    "Its name"
    chat_id: str
    "The chat"
    error: str
    "Why"


class _BotFailedEventRequired(TypedDict):
    id: int | None
    event: Literal["bot.failed"]
    device: str
    at: int
    data: BotFailedPayload


class BotFailedEvent(_BotFailedEventRequired, total=False):
    "The service behind a bot gave no answer."

    ids: List[str]


class _BotFailedWebhookRequired(TypedDict):
    event: Literal["bot.failed"]
    device_id: str
    timestamp: str
    payload: BotFailedPayload


class BotFailedWebhook(_BotFailedWebhookRequired, total=False):
    "The service behind a bot gave no answer."

    device_jid: str


class BotPausedPayload(TypedDict):
    bot: str | None
    "The id of the bot. Nothing when it was removed"
    bot_name: str | None
    "Its name"
    chat_id: str
    "The chat"
    reason: str
    "`person`, `word`, `request`, `chatwoot`, `silence` or `too_many`"
    until: float | None
    "Until when, in Unix seconds. Nothing when somebody has to wake it"


class _BotPausedEventRequired(TypedDict):
    id: int | None
    event: Literal["bot.paused"]
    device: str
    at: int
    data: BotPausedPayload


class BotPausedEvent(_BotPausedEventRequired, total=False):
    "A person took over, or the bot has to be quiet."

    ids: List[str]


class _BotPausedWebhookRequired(TypedDict):
    event: Literal["bot.paused"]
    device_id: str
    timestamp: str
    payload: BotPausedPayload


class BotPausedWebhook(_BotPausedWebhookRequired, total=False):
    "A person took over, or the bot has to be quiet."

    device_jid: str


class BotResumedPayload(TypedDict):
    bot: str | None
    "The id of the bot. Nothing when it was removed"
    bot_name: str | None
    "Its name"
    chat_id: str
    "The chat"
    reason: str
    "Why, such as `time` or `request`"


class _BotResumedEventRequired(TypedDict):
    id: int | None
    event: Literal["bot.resumed"]
    device: str
    at: int
    data: BotResumedPayload


class BotResumedEvent(_BotResumedEventRequired, total=False):
    "The bot answers again."

    ids: List[str]


class _BotResumedWebhookRequired(TypedDict):
    event: Literal["bot.resumed"]
    device_id: str
    timestamp: str
    payload: BotResumedPayload


class BotResumedWebhook(_BotResumedWebhookRequired, total=False):
    "The bot answers again."

    device_jid: str


class BotStartedPayload(TypedDict):
    bot: str
    "The id of the bot"
    bot_name: str
    "Its name"
    chat_id: str
    "The chat"
    conversation: str
    "The id of this talk"


class _BotStartedEventRequired(TypedDict):
    id: int | None
    event: Literal["bot.started"]
    device: str
    at: int
    data: BotStartedPayload


class BotStartedEvent(_BotStartedEventRequired, total=False):
    "A bot began to talk with somebody."

    ids: List[str]


class _BotStartedWebhookRequired(TypedDict):
    event: Literal["bot.started"]
    device_id: str
    timestamp: str
    payload: BotStartedPayload


class BotStartedWebhook(_BotStartedWebhookRequired, total=False):
    "A bot began to talk with somebody."

    device_jid: str


_CallAcceptPayloadRequired = TypedDict("_CallAcceptPayloadRequired", {"by": "str", "call_id": "str", "from": "str", "sender_display_name": "str", "state": "str", "timestamp": "str", "video": "bool"})


class CallAcceptPayload(_CallAcceptPayloadRequired, total=False):
    group_jid: str
    "The group, for a call in one"
    reason: str
    "Why it ended"
    remote_platform: str
    "The kind of phone on the other side"
    remote_version: str
    "Its version of WhatsApp"


class _CallAcceptEventRequired(TypedDict):
    id: int | None
    event: Literal["call.accept"]
    device: str
    at: int
    data: CallAcceptPayload


class CallAcceptEvent(_CallAcceptEventRequired, total=False):
    "A call was taken, here or on the phone."

    ids: List[str]


class _CallAcceptWebhookRequired(TypedDict):
    event: Literal["call.accept"]
    device_id: str
    timestamp: str
    payload: CallAcceptPayload


class CallAcceptWebhook(_CallAcceptWebhookRequired, total=False):
    "A call was taken, here or on the phone."

    device_jid: str


class CallConnectedPayload(TypedDict):
    call_id: str
    "The id of the call"
    direction: str
    "`incoming` or `outgoing`"
    peer: str
    "The person on the other side"
    video: bool
    "Whether it has a picture"


class _CallConnectedEventRequired(TypedDict):
    id: int | None
    event: Literal["call.connected"]
    device: str
    at: int
    data: CallConnectedPayload


class CallConnectedEvent(_CallConnectedEventRequired, total=False):
    "A call that WavePost takes part in has sound."

    ids: List[str]


class _CallConnectedWebhookRequired(TypedDict):
    event: Literal["call.connected"]
    device_id: str
    timestamp: str
    payload: CallConnectedPayload


class CallConnectedWebhook(_CallConnectedWebhookRequired, total=False):
    "A call that WavePost takes part in has sound."

    device_jid: str


class CallEndedPayload(TypedDict):
    call_id: str
    "The id of the call"
    direction: str
    "`incoming` or `outgoing`"
    peer: str
    "The person on the other side"
    reason: str
    "Why it ended"
    seconds: float
    "How long it was"
    video: bool
    "Whether it has a picture"


class _CallEndedEventRequired(TypedDict):
    id: int | None
    event: Literal["call.ended"]
    device: str
    at: int
    data: CallEndedPayload


class CallEndedEvent(_CallEndedEventRequired, total=False):
    "A call that WavePost took part in is over."

    ids: List[str]


class _CallEndedWebhookRequired(TypedDict):
    event: Literal["call.ended"]
    device_id: str
    timestamp: str
    payload: CallEndedPayload


class CallEndedWebhook(_CallEndedWebhookRequired, total=False):
    "A call that WavePost took part in is over."

    device_jid: str


CallLoggedPayload = TypedDict("CallLoggedPayload", {"call_id": "str", "direction": "str", "from": "str", "group_jid": "str | None", "seconds": "float", "sender_display_name": "str", "state": "str", "timestamp": "str", "video": "bool"})


class _CallLoggedEventRequired(TypedDict):
    id: int | None
    event: Literal["call.logged"]
    device: str
    at: int
    data: CallLoggedPayload


class CallLoggedEvent(_CallLoggedEventRequired, total=False):
    "A call was made or taken on the phone itself, and is over. `GET /v1/devices/{device}/calls` lists them all, also those from before the link."

    ids: List[str]


class _CallLoggedWebhookRequired(TypedDict):
    event: Literal["call.logged"]
    device_id: str
    timestamp: str
    payload: CallLoggedPayload


class CallLoggedWebhook(_CallLoggedWebhookRequired, total=False):
    "A call was made or taken on the phone itself, and is over. `GET /v1/devices/{device}/calls` lists them all, also those from before the link."

    device_jid: str


_CallOfferPayloadRequired = TypedDict("_CallOfferPayloadRequired", {"auto_rejected": "bool", "call_id": "str", "from": "str", "sender_display_name": "str", "state": "str", "timestamp": "str", "video": "bool"})


class CallOfferPayload(_CallOfferPayloadRequired, total=False):
    group_jid: str
    "The group, for a call in one"
    reason: str
    "Why it ended before it rang"
    remote_platform: str
    "The kind of phone on the other side"
    remote_version: str
    "Its version of WhatsApp"


class _CallOfferEventRequired(TypedDict):
    id: int | None
    event: Literal["call.offer"]
    device: str
    at: int
    data: CallOfferPayload


class CallOfferEvent(_CallOfferEventRequired, total=False):
    "Somebody calls."

    ids: List[str]


class _CallOfferWebhookRequired(TypedDict):
    event: Literal["call.offer"]
    device_id: str
    timestamp: str
    payload: CallOfferPayload


class CallOfferWebhook(_CallOfferWebhookRequired, total=False):
    "Somebody calls."

    device_jid: str


class CallRecordingPayload(TypedDict):
    call_id: str
    "The call"
    media_id: str
    "The file, for `media.get`"
    seconds: float
    "How long it is"


class _CallRecordingEventRequired(TypedDict):
    id: int | None
    event: Literal["call.recording"]
    device: str
    at: int
    data: CallRecordingPayload


class CallRecordingEvent(_CallRecordingEventRequired, total=False):
    "The recording of a call is ready."

    ids: List[str]


class _CallRecordingWebhookRequired(TypedDict):
    event: Literal["call.recording"]
    device_id: str
    timestamp: str
    payload: CallRecordingPayload


class CallRecordingWebhook(_CallRecordingWebhookRequired, total=False):
    "The recording of a call is ready."

    device_jid: str


_CallRejectPayloadRequired = TypedDict("_CallRejectPayloadRequired", {"by": "str", "call_id": "str", "from": "str", "sender_display_name": "str", "state": "str", "timestamp": "str", "video": "bool"})


class CallRejectPayload(_CallRejectPayloadRequired, total=False):
    group_jid: str
    "The group, for a call in one"
    reason: str
    "Why it ended"
    remote_platform: str
    "The kind of phone on the other side"
    remote_version: str
    "Its version of WhatsApp"


class _CallRejectEventRequired(TypedDict):
    id: int | None
    event: Literal["call.reject"]
    device: str
    at: int
    data: CallRejectPayload


class CallRejectEvent(_CallRejectEventRequired, total=False):
    "A call was refused, here or on the phone."

    ids: List[str]


class _CallRejectWebhookRequired(TypedDict):
    event: Literal["call.reject"]
    device_id: str
    timestamp: str
    payload: CallRejectPayload


class CallRejectWebhook(_CallRejectWebhookRequired, total=False):
    "A call was refused, here or on the phone."

    device_jid: str


_CallTerminatePayloadRequired = TypedDict("_CallTerminatePayloadRequired", {"by": "str", "call_id": "str", "from": "str", "sender_display_name": "str", "state": "str", "timestamp": "str", "video": "bool"})


class CallTerminatePayload(_CallTerminatePayloadRequired, total=False):
    group_jid: str
    "The group, for a call in one"
    reason: str
    "Why it ended"
    remote_platform: str
    "The kind of phone on the other side"
    remote_version: str
    "Its version of WhatsApp"


class _CallTerminateEventRequired(TypedDict):
    id: int | None
    event: Literal["call.terminate"]
    device: str
    at: int
    data: CallTerminatePayload


class CallTerminateEvent(_CallTerminateEventRequired, total=False):
    "A call is over."

    ids: List[str]


class _CallTerminateWebhookRequired(TypedDict):
    event: Literal["call.terminate"]
    device_id: str
    timestamp: str
    payload: CallTerminatePayload


class CallTerminateWebhook(_CallTerminateWebhookRequired, total=False):
    "A call is over."

    device_jid: str


class _ChatChangedPayloadRequired(TypedDict):
    changes: List[Any]
    "The names of the fields that changed"
    chat_id: str
    "The chat"


class ChatChangedPayload(_ChatChangedPayloadRequired, total=False):
    archived: bool
    "Whether it is archived"
    cleared: bool
    "Yes when its messages were removed"
    deleted: bool
    "Yes when it was deleted"
    disappearing_seconds: float | None
    "How long new messages stay"
    muted_until: float | None
    "Until when it is silent, in Unix seconds"
    pinned: bool
    "Whether it is pinned"
    read: bool
    "Whether it counts as read"


class _ChatChangedEventRequired(TypedDict):
    id: int | None
    event: Literal["chat.changed"]
    device: str
    at: int
    data: ChatChangedPayload


class ChatChangedEvent(_ChatChangedEventRequired, total=False):
    "A chat was read, archived, pinned, muted, cleared or deleted, on the phone or here. Only what changed is told."

    ids: List[str]


class _ChatChangedWebhookRequired(TypedDict):
    event: Literal["chat.changed"]
    device_id: str
    timestamp: str
    payload: ChatChangedPayload


class ChatChangedWebhook(_ChatChangedWebhookRequired, total=False):
    "A chat was read, archived, pinned, muted, cleared or deleted, on the phone or here. Only what changed is told."

    device_jid: str


_ChatPresencePayloadRequired = TypedDict("_ChatPresencePayloadRequired", {"chat_id": "str", "from": "str", "is_group": "bool", "media": "str", "sender_display_name": "str", "state": "str"})


class ChatPresencePayload(_ChatPresencePayloadRequired, total=False):
    from_lid: str
    "Their hidden id"


class _ChatPresenceEventRequired(TypedDict):
    id: int | None
    event: Literal["chat_presence"]
    device: str
    at: int
    data: ChatPresencePayload


class ChatPresenceEvent(_ChatPresenceEventRequired, total=False):
    "Somebody writes, records or stopped."

    ids: List[str]


class _ChatPresenceWebhookRequired(TypedDict):
    event: Literal["chat_presence"]
    device_id: str
    timestamp: str
    payload: ChatPresencePayload


class ChatPresenceWebhook(_ChatPresenceWebhookRequired, total=False):
    "Somebody writes, records or stopped."

    device_jid: str


class CloudNewsPayload(TypedDict):
    about: str
    "What it is about, by Meta's name, such as `message_template_status_update`"
    data: str | Dict[str, Any] | None
    "What Meta said"


class _CloudNewsEventRequired(TypedDict):
    id: int | None
    event: Literal["cloud.news"]
    device: str
    at: int
    data: CloudNewsPayload


class CloudNewsEvent(_CloudNewsEventRequired, total=False):
    "Meta said something about a number on the official API that is no message: a template was approved or refused, the quality of the number changed, somebody asked for no more advertising, or a form went wrong. `data` is Meta's own text."

    ids: List[str]


class _CloudNewsWebhookRequired(TypedDict):
    event: Literal["cloud.news"]
    device_id: str
    timestamp: str
    payload: CloudNewsPayload


class CloudNewsWebhook(_CloudNewsWebhookRequired, total=False):
    "Meta said something about a number on the official API that is no message: a template was approved or refused, the quality of the number changed, somebody asked for no more advertising, or a form went wrong. `data` is Meta's own text."

    device_jid: str


class CommunityGroupsPayload(TypedDict):
    by: str | None
    "Who did it"
    chat_id: str
    "The community"
    groups: List[Any]
    "The groups"
    linked: bool
    "No when they left"
    reason: str | None
    "Why they left"


class _CommunityGroupsEventRequired(TypedDict):
    id: int | None
    event: Literal["community.groups"]
    device: str
    at: int
    data: CommunityGroupsPayload


class CommunityGroupsEvent(_CommunityGroupsEventRequired, total=False):
    "Groups came into a community or left it."

    ids: List[str]


class _CommunityGroupsWebhookRequired(TypedDict):
    event: Literal["community.groups"]
    device_id: str
    timestamp: str
    payload: CommunityGroupsPayload


class CommunityGroupsWebhook(_CommunityGroupsWebhookRequired, total=False):
    "Groups came into a community or left it."

    device_jid: str


class ContactAboutPayload(TypedDict):
    id: str
    "Who"
    removed: bool
    "Yes when it is empty now"


class _ContactAboutEventRequired(TypedDict):
    id: int | None
    event: Literal["contact.about"]
    device: str
    at: int
    data: ContactAboutPayload


class ContactAboutEvent(_ContactAboutEventRequired, total=False):
    "Somebody wrote something new about themselves."

    ids: List[str]


class _ContactAboutWebhookRequired(TypedDict):
    event: Literal["contact.about"]
    device_id: str
    timestamp: str
    payload: ContactAboutPayload


class ContactAboutWebhook(_ContactAboutWebhookRequired, total=False):
    "Somebody wrote something new about themselves."

    device_jid: str


class ContactBlockedPayload(TypedDict):
    id: str
    "Who"


class _ContactBlockedEventRequired(TypedDict):
    id: int | None
    event: Literal["contact.blocked"]
    device: str
    at: int
    data: ContactBlockedPayload


class ContactBlockedEvent(_ContactBlockedEventRequired, total=False):
    "This number blocked somebody."

    ids: List[str]


class _ContactBlockedWebhookRequired(TypedDict):
    event: Literal["contact.blocked"]
    device_id: str
    timestamp: str
    payload: ContactBlockedPayload


class ContactBlockedWebhook(_ContactBlockedWebhookRequired, total=False):
    "This number blocked somebody."

    device_jid: str


class ContactFavoritesPayload(TypedDict):
    ids: List[Any]
    "All of them now"


class _ContactFavoritesEventRequired(TypedDict):
    id: int | None
    event: Literal["contact.favorites"]
    device: str
    at: int
    data: ContactFavoritesPayload


class ContactFavoritesEvent(_ContactFavoritesEventRequired, total=False):
    "The favourites on the phone changed."

    ids: List[str]


class _ContactFavoritesWebhookRequired(TypedDict):
    event: Literal["contact.favorites"]
    device_id: str
    timestamp: str
    payload: ContactFavoritesPayload


class ContactFavoritesWebhook(_ContactFavoritesWebhookRequired, total=False):
    "The favourites on the phone changed."

    device_jid: str


class ContactNumberChangedPayload(TypedDict):
    id: str
    "The new number"
    old_id: str
    "The old one"


class _ContactNumberChangedEventRequired(TypedDict):
    id: int | None
    event: Literal["contact.number_changed"]
    device: str
    at: int
    data: ContactNumberChangedPayload


class ContactNumberChangedEvent(_ContactNumberChangedEventRequired, total=False):
    "Somebody moved to a new number and told WhatsApp."

    ids: List[str]


class _ContactNumberChangedWebhookRequired(TypedDict):
    event: Literal["contact.number_changed"]
    device_id: str
    timestamp: str
    payload: ContactNumberChangedPayload


class ContactNumberChangedWebhook(_ContactNumberChangedWebhookRequired, total=False):
    "Somebody moved to a new number and told WhatsApp."

    device_jid: str


class ContactOptedInPayload(TypedDict):
    chat_id: str
    "Who"


class _ContactOptedInEventRequired(TypedDict):
    id: int | None
    event: Literal["contact.opted_in"]
    device: str
    at: int
    data: ContactOptedInPayload


class ContactOptedInEvent(_ContactOptedInEventRequired, total=False):
    "Somebody wants to hear from you again. Webhooks and the log."

    ids: List[str]


class _ContactOptedInWebhookRequired(TypedDict):
    event: Literal["contact.opted_in"]
    device_id: str
    timestamp: str
    payload: ContactOptedInPayload


class ContactOptedInWebhook(_ContactOptedInWebhookRequired, total=False):
    "Somebody wants to hear from you again. Webhooks and the log."

    device_jid: str


class ContactOptedOutPayload(TypedDict):
    chat_id: str
    "Who"


class _ContactOptedOutEventRequired(TypedDict):
    id: int | None
    event: Literal["contact.opted_out"]
    device: str
    at: int
    data: ContactOptedOutPayload


class ContactOptedOutEvent(_ContactOptedOutEventRequired, total=False):
    "Somebody wrote a word such as STOP. Campaigns leave them out from now on. Webhooks and the log."

    ids: List[str]


class _ContactOptedOutWebhookRequired(TypedDict):
    event: Literal["contact.opted_out"]
    device_id: str
    timestamp: str
    payload: ContactOptedOutPayload


class ContactOptedOutWebhook(_ContactOptedOutWebhookRequired, total=False):
    "Somebody wrote a word such as STOP. Campaigns leave them out from now on. Webhooks and the log."

    device_jid: str


class ContactPhoneNotePayload(TypedDict):
    id: str
    "Who"
    note: str | None
    "The note now"


class _ContactPhoneNoteEventRequired(TypedDict):
    id: int | None
    event: Literal["contact.phone_note"]
    device: str
    at: int
    data: ContactPhoneNotePayload


class ContactPhoneNoteEvent(_ContactPhoneNoteEventRequired, total=False):
    "The note about somebody in WhatsApp Business changed."

    ids: List[str]


class _ContactPhoneNoteWebhookRequired(TypedDict):
    event: Literal["contact.phone_note"]
    device_id: str
    timestamp: str
    payload: ContactPhoneNotePayload


class ContactPhoneNoteWebhook(_ContactPhoneNoteWebhookRequired, total=False):
    "The note about somebody in WhatsApp Business changed."

    device_jid: str


class ContactPicturePayload(TypedDict):
    id: str
    "Who"
    removed: bool
    "Yes when they have none now"


class _ContactPictureEventRequired(TypedDict):
    id: int | None
    event: Literal["contact.picture"]
    device: str
    at: int
    data: ContactPicturePayload


class ContactPictureEvent(_ContactPictureEventRequired, total=False):
    "Somebody has a new picture."

    ids: List[str]


class _ContactPictureWebhookRequired(TypedDict):
    event: Literal["contact.picture"]
    device_id: str
    timestamp: str
    payload: ContactPicturePayload


class ContactPictureWebhook(_ContactPictureWebhookRequired, total=False):
    "Somebody has a new picture."

    device_jid: str


class ContactUnblockedPayload(TypedDict):
    id: str
    "Who"


class _ContactUnblockedEventRequired(TypedDict):
    id: int | None
    event: Literal["contact.unblocked"]
    device: str
    at: int
    data: ContactUnblockedPayload


class ContactUnblockedEvent(_ContactUnblockedEventRequired, total=False):
    "This number no longer blocks somebody."

    ids: List[str]


class _ContactUnblockedWebhookRequired(TypedDict):
    event: Literal["contact.unblocked"]
    device_id: str
    timestamp: str
    payload: ContactUnblockedPayload


class ContactUnblockedWebhook(_ContactUnblockedWebhookRequired, total=False):
    "This number no longer blocks somebody."

    device_jid: str


class DeviceConnectedPayload(TypedDict):
    jid: str
    "The number"
    name: str
    "The name it shows"


class _DeviceConnectedEventRequired(TypedDict):
    id: int | None
    event: Literal["device.connected"]
    device: str
    at: int
    data: DeviceConnectedPayload


class DeviceConnectedEvent(_DeviceConnectedEventRequired, total=False):
    "The number is linked and online."

    ids: List[str]


class _DeviceConnectedWebhookRequired(TypedDict):
    event: Literal["device.connected"]
    device_id: str
    timestamp: str
    payload: DeviceConnectedPayload


class DeviceConnectedWebhook(_DeviceConnectedWebhookRequired, total=False):
    "The number is linked and online."

    device_jid: str


class _DeviceCreatedEventRequired(TypedDict):
    id: int | None
    event: Literal["device.created"]
    device: str
    at: int
    data: Dict[str, Any]


class DeviceCreatedEvent(_DeviceCreatedEventRequired, total=False):
    "A device was made here. It has no number yet."

    ids: List[str]


class _DeviceCreatedWebhookRequired(TypedDict):
    event: Literal["device.created"]
    device_id: str
    timestamp: str
    payload: Dict[str, Any]


class DeviceCreatedWebhook(_DeviceCreatedWebhookRequired, total=False):
    "A device was made here. It has no number yet."

    device_jid: str


class _DeviceDisconnectedPayloadRequired(TypedDict):
    auto_reconnect: bool
    "Whether it comes back by itself"
    reason: str
    "Why"


class DeviceDisconnectedPayload(_DeviceDisconnectedPayloadRequired, total=False):
    code: float
    "The code WhatsApp gave"
    message: str
    "What that means"


class _DeviceDisconnectedEventRequired(TypedDict):
    id: int | None
    event: Literal["device.disconnected"]
    device: str
    at: int
    data: DeviceDisconnectedPayload


class DeviceDisconnectedEvent(_DeviceDisconnectedEventRequired, total=False):
    "The connection is gone."

    ids: List[str]


class _DeviceDisconnectedWebhookRequired(TypedDict):
    event: Literal["device.disconnected"]
    device_id: str
    timestamp: str
    payload: DeviceDisconnectedPayload


class DeviceDisconnectedWebhook(_DeviceDisconnectedWebhookRequired, total=False):
    "The connection is gone."

    device_jid: str


class DeviceLinkFailedPayload(TypedDict):
    message: str
    "Why, as a sentence"
    reason: str
    "Why, as a word for programs"
    todo: str
    "What to do now"


class _DeviceLinkFailedEventRequired(TypedDict):
    id: int | None
    event: Literal["device.link_failed"]
    device: str
    at: int
    data: DeviceLinkFailedPayload


class DeviceLinkFailedEvent(_DeviceLinkFailedEventRequired, total=False):
    "Linking did not work."

    ids: List[str]


class _DeviceLinkFailedWebhookRequired(TypedDict):
    event: Literal["device.link_failed"]
    device_id: str
    timestamp: str
    payload: DeviceLinkFailedPayload


class DeviceLinkFailedWebhook(_DeviceLinkFailedWebhookRequired, total=False):
    "Linking did not work."

    device_jid: str


class DeviceLoggedOutPayload(TypedDict):
    code: float
    "The code WhatsApp gave"
    message: str
    "Why, as a sentence"
    on_connect: bool
    "Whether it was told while connecting"
    reason: str
    "Why, as a word for programs"


class _DeviceLoggedOutEventRequired(TypedDict):
    id: int | None
    event: Literal["device.logged_out"]
    device: str
    at: int
    data: DeviceLoggedOutPayload


class DeviceLoggedOutEvent(_DeviceLoggedOutEventRequired, total=False):
    "The number is no longer linked and has to scan again."

    ids: List[str]


class _DeviceLoggedOutWebhookRequired(TypedDict):
    event: Literal["device.logged_out"]
    device_id: str
    timestamp: str
    payload: DeviceLoggedOutPayload


class DeviceLoggedOutWebhook(_DeviceLoggedOutWebhookRequired, total=False):
    "The number is no longer linked and has to scan again."

    device_jid: str


class DeviceOutdatedPayload(TypedDict):
    retrying: bool
    "Yes when a newer one was found and is being tried"


class _DeviceOutdatedEventRequired(TypedDict):
    id: int | None
    event: Literal["device.outdated"]
    device: str
    at: int
    data: DeviceOutdatedPayload


class DeviceOutdatedEvent(_DeviceOutdatedEventRequired, total=False):
    "WhatsApp wants a newer version of its web client."

    ids: List[str]


class _DeviceOutdatedWebhookRequired(TypedDict):
    event: Literal["device.outdated"]
    device_id: str
    timestamp: str
    payload: DeviceOutdatedPayload


class DeviceOutdatedWebhook(_DeviceOutdatedWebhookRequired, total=False):
    "WhatsApp wants a newer version of its web client."

    device_jid: str


class DevicePasskeyPayload(TypedDict):
    code: str | None
    "The code that both sides show"
    error: str | None
    "Why it failed"
    status: str
    "Which step"


class _DevicePasskeyEventRequired(TypedDict):
    id: int | None
    event: Literal["device.passkey"]
    device: str
    at: int
    data: DevicePasskeyPayload


class DevicePasskeyEvent(_DevicePasskeyEventRequired, total=False):
    "The phone wants a passkey step while linking."

    ids: List[str]


class _DevicePasskeyWebhookRequired(TypedDict):
    event: Literal["device.passkey"]
    device_id: str
    timestamp: str
    payload: DevicePasskeyPayload


class DevicePasskeyWebhook(_DevicePasskeyWebhookRequired, total=False):
    "The phone wants a passkey step while linking."

    device_jid: str


class _DeviceQrPayloadRequired(TypedDict):
    expires_at: float
    "When it ends, in Unix seconds"


class DeviceQrPayload(_DeviceQrPayloadRequired, total=False):
    code: str
    "The text inside the QR code"
    picture: str
    "Where to load it as a PNG, without a key"
    png: str
    "The same picture as a `data:` address"


class _DeviceQrEventRequired(TypedDict):
    id: int | None
    event: Literal["device.qr"]
    device: str
    at: int
    data: DeviceQrPayload


class DeviceQrEvent(_DeviceQrEventRequired, total=False):
    "A new code to scan. A webhook gets it only when it asks for it by name, with everything below. The live stream says when the code ends, and `GET /v1/devices/{device}/qr` gives the code."

    ids: List[str]


class _DeviceQrWebhookRequired(TypedDict):
    event: Literal["device.qr"]
    device_id: str
    timestamp: str
    payload: DeviceQrPayload


class DeviceQrWebhook(_DeviceQrWebhookRequired, total=False):
    "A new code to scan. A webhook gets it only when it asks for it by name, with everything below. The live stream says when the code ends, and `GET /v1/devices/{device}/qr` gives the code."

    device_jid: str


class _DeviceQrExpiredEventRequired(TypedDict):
    id: int | None
    event: Literal["device.qr_expired"]
    device: str
    at: int
    data: Dict[str, Any]


class DeviceQrExpiredEvent(_DeviceQrExpiredEventRequired, total=False):
    "Nobody scanned the code in time. A webhook gets it only when it asks for it by name."

    ids: List[str]


class _DeviceQrExpiredWebhookRequired(TypedDict):
    event: Literal["device.qr_expired"]
    device_id: str
    timestamp: str
    payload: Dict[str, Any]


class DeviceQrExpiredWebhook(_DeviceQrExpiredWebhookRequired, total=False):
    "Nobody scanned the code in time. A webhook gets it only when it asks for it by name."

    device_jid: str


class DeviceReachoutTimelockPayload(TypedDict):
    ends_at: str | None
    "Until when"
    is_active: bool
    "No when it may again"
    reason: str | None
    "The code WhatsApp gave"


class _DeviceReachoutTimelockEventRequired(TypedDict):
    id: int | None
    event: Literal["device.reachout_timelock"]
    device: str
    at: int
    data: DeviceReachoutTimelockPayload


class DeviceReachoutTimelockEvent(_DeviceReachoutTimelockEventRequired, total=False):
    "WhatsApp does not let the number start new chats, or lets it again."

    ids: List[str]


class _DeviceReachoutTimelockWebhookRequired(TypedDict):
    event: Literal["device.reachout_timelock"]
    device_id: str
    timestamp: str
    payload: DeviceReachoutTimelockPayload


class DeviceReachoutTimelockWebhook(_DeviceReachoutTimelockWebhookRequired, total=False):
    "WhatsApp does not let the number start new chats, or lets it again."

    device_jid: str


class _DeviceRemovedEventRequired(TypedDict):
    id: int | None
    event: Literal["device.removed"]
    device: str
    at: int
    data: Dict[str, Any]


class DeviceRemovedEvent(_DeviceRemovedEventRequired, total=False):
    "The device was removed with everything in it. This one is not in the log of deliveries, because that is gone too."

    ids: List[str]


class _DeviceRemovedWebhookRequired(TypedDict):
    event: Literal["device.removed"]
    device_id: str
    timestamp: str
    payload: Dict[str, Any]


class DeviceRemovedWebhook(_DeviceRemovedWebhookRequired, total=False):
    "The device was removed with everything in it. This one is not in the log of deliveries, because that is gone too."

    device_jid: str


class DeviceSelfTestPayload(TypedDict):
    at: float
    "When, in Unix seconds"
    error: str | None
    "What does not"
    ok: bool
    "Whether it works"
    reconnected: bool
    "Whether it got a new connection"
    took_ms: float
    "How long the test took"


class _DeviceSelfTestEventRequired(TypedDict):
    id: int | None
    event: Literal["device.self_test"]
    device: str
    at: int
    data: DeviceSelfTestPayload


class DeviceSelfTestEvent(_DeviceSelfTestEventRequired, total=False):
    "A number that heard nothing for long was tried by itself."

    ids: List[str]


class _DeviceSelfTestWebhookRequired(TypedDict):
    event: Literal["device.self_test"]
    device_id: str
    timestamp: str
    payload: DeviceSelfTestPayload


class DeviceSelfTestWebhook(_DeviceSelfTestWebhookRequired, total=False):
    "A number that heard nothing for long was tried by itself."

    device_jid: str


class DeviceTemporaryBanPayload(TypedDict):
    code: float
    "The code WhatsApp gave"
    expires_at: str
    "Until when"
    expires_in_seconds: float
    "How long"
    reason: str
    "What it means"


class _DeviceTemporaryBanEventRequired(TypedDict):
    id: int | None
    event: Literal["device.temporary_ban"]
    device: str
    at: int
    data: DeviceTemporaryBanPayload


class DeviceTemporaryBanEvent(_DeviceTemporaryBanEventRequired, total=False):
    "WhatsApp shut the number out for a while."

    ids: List[str]


class _DeviceTemporaryBanWebhookRequired(TypedDict):
    event: Literal["device.temporary_ban"]
    device_id: str
    timestamp: str
    payload: DeviceTemporaryBanPayload


class DeviceTemporaryBanWebhook(_DeviceTemporaryBanWebhookRequired, total=False):
    "WhatsApp shut the number out for a while."

    device_jid: str


class FollowUpAnsweredPayload(TypedDict):
    chat_id: str
    "The person"
    id: str
    "The follow-up"
    sent: float
    "How many messages WhatsApp had accepted by then"


class _FollowUpAnsweredEventRequired(TypedDict):
    id: int | None
    event: Literal["follow_up.answered"]
    device: str
    at: int
    data: FollowUpAnsweredPayload


class FollowUpAnsweredEvent(_FollowUpAnsweredEventRequired, total=False):
    "A person answered, so the rest of a follow-up stays unsent. A reaction and a vote count as answers too."

    ids: List[str]


class _FollowUpAnsweredWebhookRequired(TypedDict):
    event: Literal["follow_up.answered"]
    device_id: str
    timestamp: str
    payload: FollowUpAnsweredPayload


class FollowUpAnsweredWebhook(_FollowUpAnsweredWebhookRequired, total=False):
    "A person answered, so the rest of a follow-up stays unsent. A reaction and a vote count as answers too."

    device_jid: str


class FollowUpEndedPayload(TypedDict):
    chat_id: str
    "The person"
    id: str
    "The follow-up"
    sent: float
    "How many messages WhatsApp accepted"
    status: str
    "`completed` after the last message, `failed` or `opted_out`"


class _FollowUpEndedEventRequired(TypedDict):
    id: int | None
    event: Literal["follow_up.ended"]
    device: str
    at: int
    data: FollowUpEndedPayload


class FollowUpEndedEvent(_FollowUpEndedEventRequired, total=False):
    "A follow-up ended for a person without an answer."

    ids: List[str]


class _FollowUpEndedWebhookRequired(TypedDict):
    event: Literal["follow_up.ended"]
    device_id: str
    timestamp: str
    payload: FollowUpEndedPayload


class FollowUpEndedWebhook(_FollowUpEndedWebhookRequired, total=False):
    "A follow-up ended for a person without an answer."

    device_jid: str


class _GroupInfoPayloadRequired(TypedDict):
    changes: List[Any]
    "What changed: `name`, `description`, `picture`, `locked`, `announce`, `join_approval`, `member_add_mode`, `ephemeral`, `invite_link`, `suspended` or `deleted`"
    chat_id: str
    "The group"


class GroupInfoPayload(_GroupInfoPayloadRequired, total=False):
    announce: bool
    "Whether only admins write"
    changed_by: str | None
    "Who did it"
    description: str | None
    "The new description"
    disappearing_timer: float
    "How long messages stay, in seconds"
    invite_link: str | None
    "The new invitation. Nothing when the old one only ended"
    join_approval: bool
    "Whether an admin lets people in"
    locked: bool
    "Whether only admins change its details"
    member_add_mode: str
    "Who may add people"
    name: str
    "The new name"
    name_set_by: str | None
    "Who gave it"
    reason: str | None
    "Why it was deleted"
    removed: bool
    "Yes when the picture is gone"
    suspended: bool
    "Whether WhatsApp closed the group"


class _GroupInfoEventRequired(TypedDict):
    id: int | None
    event: Literal["group.info"]
    device: str
    at: int
    data: GroupInfoPayload


class GroupInfoEvent(_GroupInfoEventRequired, total=False):
    "Something about a group changed. Only that is told."

    ids: List[str]


class _GroupInfoWebhookRequired(TypedDict):
    event: Literal["group.info"]
    device_id: str
    timestamp: str
    payload: GroupInfoPayload


class GroupInfoWebhook(_GroupInfoWebhookRequired, total=False):
    "Something about a group changed. Only that is told."

    device_jid: str


class GroupJoinedPayload(TypedDict):
    by: str | None
    "Who added it"
    chat_id: str
    "The group"


class _GroupJoinedEventRequired(TypedDict):
    id: int | None
    event: Literal["group.joined"]
    device: str
    at: int
    data: GroupJoinedPayload


class GroupJoinedEvent(_GroupJoinedEventRequired, total=False):
    "This number is in a group it was not in before."

    ids: List[str]


class _GroupJoinedWebhookRequired(TypedDict):
    event: Literal["group.joined"]
    device_id: str
    timestamp: str
    payload: GroupJoinedPayload


class GroupJoinedWebhook(_GroupJoinedWebhookRequired, total=False):
    "This number is in a group it was not in before."

    device_jid: str


class _GroupParticipantsPayloadRequired(TypedDict):
    chat_id: str
    "The group"
    jids: List[Any]
    "Who"
    type: str
    "`join`, `leave`, `promote`, `demote`, `request` or `request_withdrawn`"


class GroupParticipantsPayload(_GroupParticipantsPayloadRequired, total=False):
    by: str | None
    "Who did it"


class _GroupParticipantsEventRequired(TypedDict):
    id: int | None
    event: Literal["group.participants"]
    device: str
    at: int
    data: GroupParticipantsPayload


class GroupParticipantsEvent(_GroupParticipantsEventRequired, total=False):
    "People came, left or have another role."

    ids: List[str]


class _GroupParticipantsWebhookRequired(TypedDict):
    event: Literal["group.participants"]
    device_id: str
    timestamp: str
    payload: GroupParticipantsPayload


class GroupParticipantsWebhook(_GroupParticipantsWebhookRequired, total=False):
    "People came, left or have another role."

    device_jid: str


class _HistoryFailedEventRequired(TypedDict):
    id: int | None
    event: Literal["history.failed"]
    device: str
    at: int
    data: Dict[str, Any]


class HistoryFailedEvent(_HistoryFailedEventRequired, total=False):
    "A part of the old messages could not be read or stored. The rest still comes in. The log says why."

    ids: List[str]


class _HistoryFailedWebhookRequired(TypedDict):
    event: Literal["history.failed"]
    device_id: str
    timestamp: str
    payload: Dict[str, Any]


class HistoryFailedWebhook(_HistoryFailedWebhookRequired, total=False):
    "A part of the old messages could not be read or stored. The rest still comes in. The log says why."

    device_jid: str


class HistoryReceivedPayload(TypedDict):
    chats: float
    "How many chats"
    left_out: float
    "How many were older than you want"
    messages: float
    "How many messages"
    progress: float | None
    "How far it is, in percent"


class _HistoryReceivedEventRequired(TypedDict):
    id: int | None
    event: Literal["history.received"]
    device: str
    at: int
    data: HistoryReceivedPayload


class HistoryReceivedEvent(_HistoryReceivedEventRequired, total=False):
    "The phone sent a part of the old messages."

    ids: List[str]


class _HistoryReceivedWebhookRequired(TypedDict):
    event: Literal["history.received"]
    device_id: str
    timestamp: str
    payload: HistoryReceivedPayload


class HistoryReceivedWebhook(_HistoryReceivedWebhookRequired, total=False):
    "The phone sent a part of the old messages."

    device_jid: str


class LabelAssociationPayload(TypedDict):
    chat_id: str
    "The chat"
    label_id: str
    "The label"
    labeled: bool
    "Whether it has it now"


class _LabelAssociationEventRequired(TypedDict):
    id: int | None
    event: Literal["label.association"]
    device: str
    at: int
    data: LabelAssociationPayload


class LabelAssociationEvent(_LabelAssociationEventRequired, total=False):
    "A chat got a label or lost it."

    ids: List[str]


class _LabelAssociationWebhookRequired(TypedDict):
    event: Literal["label.association"]
    device_id: str
    timestamp: str
    payload: LabelAssociationPayload


class LabelAssociationWebhook(_LabelAssociationWebhookRequired, total=False):
    "A chat got a label or lost it."

    device_jid: str


class _LabelEditPayloadRequired(TypedDict):
    deleted: bool
    "Yes when it is gone"
    label_id: str
    "The label"


class LabelEditPayload(_LabelEditPayloadRequired, total=False):
    color: float | None
    "The number of its colour"
    is_active: bool | None
    "Whether it is in use"
    is_immutable: bool | None
    "Whether it cannot be changed"
    mute_end_time_ms: float | None
    "Until when it is silent"
    name: str | None
    "Its name"
    order_index: float | None
    "Its place"
    predefined_id: str | None
    "The id of a label WhatsApp made"
    type: str | None
    "What kind it is"


class _LabelEditEventRequired(TypedDict):
    id: int | None
    event: Literal["label.edit"]
    device: str
    at: int
    data: LabelEditPayload


class LabelEditEvent(_LabelEditEventRequired, total=False):
    "A label is new, changed or gone."

    ids: List[str]


class _LabelEditWebhookRequired(TypedDict):
    event: Literal["label.edit"]
    device_id: str
    timestamp: str
    payload: LabelEditPayload


class LabelEditWebhook(_LabelEditWebhookRequired, total=False):
    "A label is new, changed or gone."

    device_jid: str


_MessagePayloadRequired = TypedDict("_MessagePayloadRequired", {"body": "str | None", "chat_id": "str", "content": "Dict[str, Any]", "from": "str", "from_name": "str", "id": "str", "is_from_me": "bool", "mentions": "List[Any]", "mentions_lid": "List[Any]", "replied_to_id": "str | None", "sender_display_name": "str", "timestamp": "str", "type": "str"})


class MessagePayload(_MessagePayloadRequired, total=False):
    album: Dict[str, Any]
    "How many pictures and videos follow"
    album_id: str
    "The message that opened the album"
    audio: str
    "The same for sound"
    buttons: Dict[str, Any]
    "Text and buttons"
    complete: bool
    "On an answer of Meta AI, which grows while it is written. No while more words follow, yes when it is whole"
    contact: Dict[str, Any]
    "A card with name, number and vCard"
    contact_fields: Dict[str, Any]
    "Your own fields of this person, such as `city`"
    contacts_array: List[Any]
    "Several of them"
    conversion: Dict[str, Any]
    "The way into the chat"
    document: str | Dict[str, Any]
    "The same for a document"
    expiration: float
    "Seconds until it disappears"
    file: Dict[str, Any]
    "The file itself as `base64`, with `mime`, `name` and `size`, for a webhook with `embed_files_mb`. `error_code` and `error` instead when it could not be put in. In `message.sent` too"
    forwarded: bool
    "Whether it was forwarded"
    forwarding_score: float
    "How many times"
    from_lid: str
    "The hidden id of the same person"
    from_username: str
    "Their WhatsApp username"
    group_status: bool
    "Yes when it stands in the status of the group, not in its chat"
    image: str | Dict[str, Any]
    "Where to load the picture with your key. With a caption it is an object of `path` and `caption`"
    interactive_reply: Dict[str, Any]
    "The same, in the words GOWA uses"
    list: Dict[str, Any]
    "A menu"
    live_location: Dict[str, Any]
    "Where somebody is who shares it live"
    location: Dict[str, Any]
    "Latitude, longitude, name and address"
    media_info: Dict[str, Any]
    "Type, size, length and hash of the file"
    mentioned_jids: List[Any]
    "The same as `mentions`, when there are any"
    mentions_me: bool
    "Yes when this number is named"
    motion_of: str
    "The picture this short video belongs to. A live or motion photo comes as two messages"
    new_chat: bool
    "Yes for the first message of a chat"
    order: Dict[str, Any]
    "An order with its total"
    poll: Dict[str, Any]
    "Question and answers"
    product: Dict[str, Any]
    "A product of a catalog"
    quoted_body: str
    "The words of that one"
    quoted_type: str
    "What kind of message that one is, such as `image`"
    raw: Dict[str, Any]
    "The message as WhatsApp sent it, for a webhook with `embed_raw`. The same JSON that `messages.raw` gives, and missing when that has nothing. `message.sent` has it for a message with a file"
    referral: Dict[str, Any]
    "The ad that led here, with `ctwa_clid`"
    replied_to_sender: str
    "Who wrote that one"
    replied_to_status: bool
    "Yes when it answers a status"
    selection: Dict[str, Any]
    "What somebody picked from a menu or pressed"
    server_id: float
    "The number of a post in a channel"
    source: str
    "`phone` when it was written on the phone of this number"
    sticker: str
    "The same for a sticker"
    video: str | Dict[str, Any]
    "The same for a video"
    video_note: str
    "The same for a round video"
    view_once: bool
    "Yes when it can be opened once"


class _MessageEventRequired(TypedDict):
    id: int | None
    event: Literal["message"]
    device: str
    at: int
    data: MessagePayload


class MessageEvent(_MessageEventRequired, total=False):
    "A message came in, or somebody wrote one on the phone of this number. With the fields of [who and where](#who-and-where)."

    ids: List[str]


class _MessageWebhookRequired(TypedDict):
    event: Literal["message"]
    device_id: str
    timestamp: str
    payload: MessagePayload


class MessageWebhook(_MessageWebhookRequired, total=False):
    "A message came in, or somebody wrote one on the phone of this number. With the fields of [who and where](#who-and-where)."

    device_jid: str


_MessageAckPayloadRequired = TypedDict("_MessageAckPayloadRequired", {"at": "str", "chat_id": "str", "from": "str", "ids": "List[Any]", "is_group": "bool", "receipt_type": "str", "receipt_type_description": "str", "sender_display_name": "str"})


class MessageAckPayload(_MessageAckPayloadRequired, total=False):
    from_lid: str
    "Their hidden id"


class _MessageAckEventRequired(TypedDict):
    id: int | None
    event: Literal["message.ack"]
    device: str
    at: int
    data: MessageAckPayload


class MessageAckEvent(_MessageAckEventRequired, total=False):
    "Somebody got, read or played your messages."

    ids: List[str]


class _MessageAckWebhookRequired(TypedDict):
    event: Literal["message.ack"]
    device_id: str
    timestamp: str
    payload: MessageAckPayload


class MessageAckWebhook(_MessageAckWebhookRequired, total=False):
    "Somebody got, read or played your messages."

    device_jid: str


MessageDeletedPayload = TypedDict("MessageDeletedPayload", {"chat_id": "str", "deleted_message_id": "str", "from": "str | None", "original_content": "str | None", "original_sender": "str | None", "original_timestamp": "str", "sender_display_name": "str | None", "timestamp": "str", "was_from_me": "bool"})


class _MessageDeletedEventRequired(TypedDict):
    id: int | None
    event: Literal["message.deleted"]
    device: str
    at: int
    data: MessageDeletedPayload


class MessageDeletedEvent(_MessageDeletedEventRequired, total=False):
    "Somebody deleted a message on the phone of this number, only for themselves."

    ids: List[str]


class _MessageDeletedWebhookRequired(TypedDict):
    event: Literal["message.deleted"]
    device_id: str
    timestamp: str
    payload: MessageDeletedPayload


class MessageDeletedWebhook(_MessageDeletedWebhookRequired, total=False):
    "Somebody deleted a message on the phone of this number, only for themselves."

    device_jid: str


_MessageEditedPayloadRequired = TypedDict("_MessageEditedPayloadRequired", {"body": "str | None", "chat_id": "str", "content": "Dict[str, Any]", "from": "str", "from_name": "str", "id": "str", "is_from_me": "bool", "original_message_id": "str", "sender_display_name": "str", "timestamp": "str"})


class MessageEditedPayload(_MessageEditedPayloadRequired, total=False):
    complete: bool
    "On an answer of Meta AI, which grows while it is written. No while more words follow, yes when it is whole"
    contact_fields: Dict[str, Any]
    "Your own fields of this person, such as `city`"
    from_lid: str
    "The hidden id of the same person"
    from_username: str
    "Their WhatsApp username"
    known: bool
    "No when WavePost never saw that message"


class _MessageEditedEventRequired(TypedDict):
    id: int | None
    event: Literal["message.edited"]
    device: str
    at: int
    data: MessageEditedPayload


class MessageEditedEvent(_MessageEditedEventRequired, total=False):
    "A message has new words. With the fields of [who and where](#who-and-where)."

    ids: List[str]


class _MessageEditedWebhookRequired(TypedDict):
    event: Literal["message.edited"]
    device_id: str
    timestamp: str
    payload: MessageEditedPayload


class MessageEditedWebhook(_MessageEditedWebhookRequired, total=False):
    "A message has new words. With the fields of [who and where](#who-and-where)."

    device_jid: str


_MessageEventAnswerPayloadRequired = TypedDict("_MessageEventAnswerPayloadRequired", {"answer": "str | None", "chat_id": "str", "event_message_id": "str", "from": "str", "from_name": "str", "id": "str", "is_from_me": "bool", "sender_display_name": "str", "timestamp": "str"})


class MessageEventAnswerPayload(_MessageEventAnswerPayloadRequired, total=False):
    contact_fields: Dict[str, Any]
    "Your own fields of this person, such as `city`"
    from_lid: str
    "The hidden id of the same person"
    from_username: str
    "Their WhatsApp username"
    reason: str
    "Why the answer cannot be read"


class _MessageEventAnswerEventRequired(TypedDict):
    id: int | None
    event: Literal["message.event_answer"]
    device: str
    at: int
    data: MessageEventAnswerPayload


class MessageEventAnswerEvent(_MessageEventAnswerEventRequired, total=False):
    "Somebody said whether they come to an event. With the fields of [who and where](#who-and-where)."

    ids: List[str]


class _MessageEventAnswerWebhookRequired(TypedDict):
    event: Literal["message.event_answer"]
    device_id: str
    timestamp: str
    payload: MessageEventAnswerPayload


class MessageEventAnswerWebhook(_MessageEventAnswerWebhookRequired, total=False):
    "Somebody said whether they come to an event. With the fields of [who and where](#who-and-where)."

    device_jid: str


class MessageFailedPayload(TypedDict):
    error: str
    "Why, in words"
    error_code: str
    "The same as a code"
    id: str
    "The message"


class _MessageFailedEventRequired(TypedDict):
    id: int | None
    event: Literal["message.failed"]
    device: str
    at: int
    data: MessageFailedPayload


class MessageFailedEvent(_MessageFailedEventRequired, total=False):
    "A message could not be sent and is not tried again."

    ids: List[str]


class _MessageFailedWebhookRequired(TypedDict):
    event: Literal["message.failed"]
    device_id: str
    timestamp: str
    payload: MessageFailedPayload


class MessageFailedWebhook(_MessageFailedWebhookRequired, total=False):
    "A message could not be sent and is not tried again."

    device_jid: str


class MessageNeedsApprovalPayload(TypedDict):
    chat: str
    "Where it wants to go"
    id: str
    "The message"
    key: str
    "The name of the key"
    kind: str
    "The kind of message"
    text: str | None
    "The words"


class _MessageNeedsApprovalEventRequired(TypedDict):
    id: int | None
    event: Literal["message.needs_approval"]
    device: str
    at: int
    data: MessageNeedsApprovalPayload


class MessageNeedsApprovalEvent(_MessageNeedsApprovalEventRequired, total=False):
    "A key that may not send alone wrote a message, and a person has to let it go. Webhooks and the log."

    ids: List[str]


class _MessageNeedsApprovalWebhookRequired(TypedDict):
    event: Literal["message.needs_approval"]
    device_id: str
    timestamp: str
    payload: MessageNeedsApprovalPayload


class MessageNeedsApprovalWebhook(_MessageNeedsApprovalWebhookRequired, total=False):
    "A key that may not send alone wrote a message, and a person has to let it go. Webhooks and the log."

    device_jid: str


_MessagePinnedPayloadRequired = TypedDict("_MessagePinnedPayloadRequired", {"chat_id": "str", "from": "str", "from_name": "str", "id": "str", "is_from_me": "bool", "pinned": "bool", "pinned_message_id": "str", "sender_display_name": "str", "timestamp": "str"})


class MessagePinnedPayload(_MessagePinnedPayloadRequired, total=False):
    contact_fields: Dict[str, Any]
    "Your own fields of this person, such as `city`"
    from_lid: str
    "The hidden id of the same person"
    from_username: str
    "Their WhatsApp username"


class _MessagePinnedEventRequired(TypedDict):
    id: int | None
    event: Literal["message.pinned"]
    device: str
    at: int
    data: MessagePinnedPayload


class MessagePinnedEvent(_MessagePinnedEventRequired, total=False):
    "Somebody pinned a message for everybody or took it down. With the fields of [who and where](#who-and-where)."

    ids: List[str]


class _MessagePinnedWebhookRequired(TypedDict):
    event: Literal["message.pinned"]
    device_id: str
    timestamp: str
    payload: MessagePinnedPayload


class MessagePinnedWebhook(_MessagePinnedWebhookRequired, total=False):
    "Somebody pinned a message for everybody or took it down. With the fields of [who and where](#who-and-where)."

    device_jid: str


_MessagePollVotePayloadRequired = TypedDict("_MessagePollVotePayloadRequired", {"chat_id": "str", "from": "str", "from_name": "str", "id": "str", "is_from_me": "bool", "options": "List[Any] | None", "poll_message_id": "str", "sender_display_name": "str", "timestamp": "str"})


class MessagePollVotePayload(_MessagePollVotePayloadRequired, total=False):
    body: str
    "The same in a sentence"
    contact_fields: Dict[str, Any]
    "Your own fields of this person, such as `city`"
    from_lid: str
    "The hidden id of the same person"
    from_username: str
    "Their WhatsApp username"
    poll: Dict[str, Any]
    "The question with every answer"
    reason: str
    "Why the vote cannot be read"


class _MessagePollVoteEventRequired(TypedDict):
    id: int | None
    event: Literal["message.poll_vote"]
    device: str
    at: int
    data: MessagePollVotePayload


class MessagePollVoteEvent(_MessagePollVoteEventRequired, total=False):
    "Somebody voted in a poll or changed the vote. With the fields of [who and where](#who-and-where)."

    ids: List[str]


class _MessagePollVoteWebhookRequired(TypedDict):
    event: Literal["message.poll_vote"]
    device_id: str
    timestamp: str
    payload: MessagePollVotePayload


class MessagePollVoteWebhook(_MessagePollVoteWebhookRequired, total=False):
    "Somebody voted in a poll or changed the vote. With the fields of [who and where](#who-and-where)."

    device_jid: str


_MessageReactionPayloadRequired = TypedDict("_MessageReactionPayloadRequired", {"chat_id": "str", "from": "str", "from_name": "str", "id": "str", "is_from_me": "bool", "reacted_message_id": "str", "reaction": "str", "sender_display_name": "str", "timestamp": "str"})


class MessageReactionPayload(_MessageReactionPayloadRequired, total=False):
    contact_fields: Dict[str, Any]
    "Your own fields of this person, such as `city`"
    from_lid: str
    "The hidden id of the same person"
    from_username: str
    "Their WhatsApp username"


class _MessageReactionEventRequired(TypedDict):
    id: int | None
    event: Literal["message.reaction"]
    device: str
    at: int
    data: MessageReactionPayload


class MessageReactionEvent(_MessageReactionEventRequired, total=False):
    "Somebody put an emoji on a message or took it away. With the fields of [who and where](#who-and-where)."

    ids: List[str]


class _MessageReactionWebhookRequired(TypedDict):
    event: Literal["message.reaction"]
    device_id: str
    timestamp: str
    payload: MessageReactionPayload


class MessageReactionWebhook(_MessageReactionWebhookRequired, total=False):
    "Somebody put an emoji on a message or took it away. With the fields of [who and where](#who-and-where)."

    device_jid: str


class MessageRefusedPayload(TypedDict):
    conversation: float
    "The conversation in Chatwoot"
    error: str
    "Why, in words"
    error_code: str
    "The same as a code"
    message: float
    "The message there"


class _MessageRefusedEventRequired(TypedDict):
    id: int | None
    event: Literal["message.refused"]
    device: str
    at: int
    data: MessageRefusedPayload


class MessageRefusedEvent(_MessageRefusedEventRequired, total=False):
    "An agent in Chatwoot wrote something that could not be sent. Webhooks and the log."

    ids: List[str]


class _MessageRefusedWebhookRequired(TypedDict):
    event: Literal["message.refused"]
    device_id: str
    timestamp: str
    payload: MessageRefusedPayload


class MessageRefusedWebhook(_MessageRefusedWebhookRequired, total=False):
    "An agent in Chatwoot wrote something that could not be sent. Webhooks and the log."

    device_jid: str


_MessageRevokedPayloadRequired = TypedDict("_MessageRevokedPayloadRequired", {"chat_id": "str", "from": "str", "from_name": "str", "id": "str", "is_from_me": "bool", "revoked_chat": "str", "revoked_from_me": "bool", "revoked_message_id": "str", "sender_display_name": "str", "timestamp": "str"})


class MessageRevokedPayload(_MessageRevokedPayloadRequired, total=False):
    contact_fields: Dict[str, Any]
    "Your own fields of this person, such as `city`"
    from_lid: str
    "The hidden id of the same person"
    from_username: str
    "Their WhatsApp username"


class _MessageRevokedEventRequired(TypedDict):
    id: int | None
    event: Literal["message.revoked"]
    device: str
    at: int
    data: MessageRevokedPayload


class MessageRevokedEvent(_MessageRevokedEventRequired, total=False):
    "A message was deleted for everybody. With the fields of [who and where](#who-and-where)."

    ids: List[str]


class _MessageRevokedWebhookRequired(TypedDict):
    event: Literal["message.revoked"]
    device_id: str
    timestamp: str
    payload: MessageRevokedPayload


class MessageRevokedWebhook(_MessageRevokedWebhookRequired, total=False):
    "A message was deleted for everybody. With the fields of [who and where](#who-and-where)."

    device_jid: str


class _MessageSentPayloadRequired(TypedDict):
    body: str | None
    "The words"
    chat_id: str
    "Where it went"
    content: Dict[str, Any]
    "The whole message"
    id: str
    "The id of the message"
    is_from_me: bool
    "Always yes"
    metadata: Dict[str, Any] | None
    "What you gave with it when you sent it"
    replied_to_id: str | None
    "The message it answers"
    source: str
    "`api`, `chatwoot` and others"
    timestamp: str
    "When it went out"
    type: str
    "The kind of message"


class MessageSentPayload(_MessageSentPayloadRequired, total=False):
    via: str
    "The device that carried it, when an important message [went another way](keep-your-number.md)"


class _MessageSentEventRequired(TypedDict):
    id: int | None
    event: Literal["message.sent"]
    device: str
    at: int
    data: MessageSentPayload


class MessageSentEvent(_MessageSentEventRequired, total=False):
    "A program or an agent sent a message, and WhatsApp took it. A webhook gets this one only when it asks for it by name. In webhooks and in the log, while the live stream has `message.state` too."

    ids: List[str]


class _MessageSentWebhookRequired(TypedDict):
    event: Literal["message.sent"]
    device_id: str
    timestamp: str
    payload: MessageSentPayload


class MessageSentWebhook(_MessageSentWebhookRequired, total=False):
    "A program or an agent sent a message, and WhatsApp took it. A webhook gets this one only when it asks for it by name. In webhooks and in the log, while the live stream has `message.state` too."

    device_jid: str


class MessageStarredPayload(TypedDict):
    chat_id: str
    "The chat"
    id: str
    "The message"
    starred: bool
    "Whether it has one now"


class _MessageStarredEventRequired(TypedDict):
    id: int | None
    event: Literal["message.starred"]
    device: str
    at: int
    data: MessageStarredPayload


class MessageStarredEvent(_MessageStarredEventRequired, total=False):
    "A message got a star or lost it, on the phone or here."

    ids: List[str]


class _MessageStarredWebhookRequired(TypedDict):
    event: Literal["message.starred"]
    device_id: str
    timestamp: str
    payload: MessageStarredPayload


class MessageStarredWebhook(_MessageStarredWebhookRequired, total=False):
    "A message got a star or lost it, on the phone or here."

    device_jid: str


_MessageUnreadablePayloadRequired = TypedDict("_MessageUnreadablePayloadRequired", {"chat_id": "str", "from": "str", "from_name": "str", "id": "str", "is_from_me": "bool", "reason": "str", "sender_display_name": "str", "timestamp": "str"})


class MessageUnreadablePayload(_MessageUnreadablePayloadRequired, total=False):
    contact_fields: Dict[str, Any]
    "Your own fields of this person, such as `city`"
    from_lid: str
    "The hidden id of the same person"
    from_username: str
    "Their WhatsApp username"


class _MessageUnreadableEventRequired(TypedDict):
    id: int | None
    event: Literal["message.unreadable"]
    device: str
    at: int
    data: MessageUnreadablePayload


class MessageUnreadableEvent(_MessageUnreadableEventRequired, total=False):
    "A message came that could not be opened. When the phone hands over its copy, `message` follows with the same `id`. With the fields of [who and where](#who-and-where)."

    ids: List[str]


class _MessageUnreadableWebhookRequired(TypedDict):
    event: Literal["message.unreadable"]
    device_id: str
    timestamp: str
    payload: MessageUnreadablePayload


class MessageUnreadableWebhook(_MessageUnreadableWebhookRequired, total=False):
    "A message came that could not be opened. When the phone hands over its copy, `message` follows with the same `id`. With the fields of [who and where](#who-and-where)."

    device_jid: str


class NewsletterMessagePayload(TypedDict):
    messages: List[Any]
    "For each post `server_id`, `forwards_count` and `reaction_counts`. A poll has `votes` too: each `option` with its `count`, and `message_id` when the post is stored here"
    newsletter_id: str
    "The channel"


class _NewsletterMessageEventRequired(TypedDict):
    id: int | None
    event: Literal["newsletter.message"]
    device: str
    at: int
    data: NewsletterMessagePayload


class NewsletterMessageEvent(_NewsletterMessageEventRequired, total=False):
    "Posts in a channel are new, or their reactions changed."

    ids: List[str]


class _NewsletterMessageWebhookRequired(TypedDict):
    event: Literal["newsletter.message"]
    device_id: str
    timestamp: str
    payload: NewsletterMessagePayload


class NewsletterMessageWebhook(_NewsletterMessageWebhookRequired, total=False):
    "Posts in a channel are new, or their reactions changed."

    device_jid: str


_PresencePayloadRequired = TypedDict("_PresencePayloadRequired", {"from": "str", "state": "str"})


class PresencePayload(_PresencePayloadRequired, total=False):
    from_lid: str
    "Their hidden id"
    last_seen: str
    "When they were last here, if they show it"


class _PresenceEventRequired(TypedDict):
    id: int | None
    event: Literal["presence"]
    device: str
    at: int
    data: PresencePayload


class PresenceEvent(_PresenceEventRequired, total=False):
    "Somebody you watch came online or left."

    ids: List[str]


class _PresenceWebhookRequired(TypedDict):
    event: Literal["presence"]
    device_id: str
    timestamp: str
    payload: PresencePayload


class PresenceWebhook(_PresenceWebhookRequired, total=False):
    "Somebody you watch came online or left."

    device_jid: str


EventName: TypeAlias = Literal["blast.completed", "blast.paused", "bot.ended", "bot.failed", "bot.paused", "bot.resumed", "bot.started", "call.accept", "call.connected", "call.ended", "call.logged", "call.offer", "call.recording", "call.reject", "call.terminate", "chat.changed", "chat_presence", "cloud.news", "community.groups", "contact.about", "contact.blocked", "contact.favorites", "contact.number_changed", "contact.opted_in", "contact.opted_out", "contact.phone_note", "contact.picture", "contact.unblocked", "device.connected", "device.created", "device.disconnected", "device.link_failed", "device.logged_out", "device.outdated", "device.passkey", "device.qr", "device.qr_expired", "device.reachout_timelock", "device.removed", "device.self_test", "device.temporary_ban", "follow_up.answered", "follow_up.ended", "group.info", "group.joined", "group.participants", "history.failed", "history.received", "label.association", "label.edit", "message", "message.ack", "message.deleted", "message.edited", "message.event_answer", "message.failed", "message.needs_approval", "message.pinned", "message.poll_vote", "message.reaction", "message.refused", "message.revoked", "message.sent", "message.starred", "message.unreadable", "newsletter.message", "presence"]


Event: TypeAlias = Union["BlastCompletedEvent", "BlastPausedEvent", "BotEndedEvent", "BotFailedEvent", "BotPausedEvent", "BotResumedEvent", "BotStartedEvent", "CallAcceptEvent", "CallConnectedEvent", "CallEndedEvent", "CallLoggedEvent", "CallOfferEvent", "CallRecordingEvent", "CallRejectEvent", "CallTerminateEvent", "ChatChangedEvent", "ChatPresenceEvent", "CloudNewsEvent", "CommunityGroupsEvent", "ContactAboutEvent", "ContactBlockedEvent", "ContactFavoritesEvent", "ContactNumberChangedEvent", "ContactOptedInEvent", "ContactOptedOutEvent", "ContactPhoneNoteEvent", "ContactPictureEvent", "ContactUnblockedEvent", "DeviceConnectedEvent", "DeviceCreatedEvent", "DeviceDisconnectedEvent", "DeviceLinkFailedEvent", "DeviceLoggedOutEvent", "DeviceOutdatedEvent", "DevicePasskeyEvent", "DeviceQrEvent", "DeviceQrExpiredEvent", "DeviceReachoutTimelockEvent", "DeviceRemovedEvent", "DeviceSelfTestEvent", "DeviceTemporaryBanEvent", "FollowUpAnsweredEvent", "FollowUpEndedEvent", "GroupInfoEvent", "GroupJoinedEvent", "GroupParticipantsEvent", "HistoryFailedEvent", "HistoryReceivedEvent", "LabelAssociationEvent", "LabelEditEvent", "MessageEvent", "MessageAckEvent", "MessageDeletedEvent", "MessageEditedEvent", "MessageEventAnswerEvent", "MessageFailedEvent", "MessageNeedsApprovalEvent", "MessagePinnedEvent", "MessagePollVoteEvent", "MessageReactionEvent", "MessageRefusedEvent", "MessageRevokedEvent", "MessageSentEvent", "MessageStarredEvent", "MessageUnreadableEvent", "NewsletterMessageEvent", "PresenceEvent"]
"An event of the live stream or of the list. `id` is None when the event is not stored."


WebhookEvent: TypeAlias = Union["BlastCompletedWebhook", "BlastPausedWebhook", "BotEndedWebhook", "BotFailedWebhook", "BotPausedWebhook", "BotResumedWebhook", "BotStartedWebhook", "CallAcceptWebhook", "CallConnectedWebhook", "CallEndedWebhook", "CallLoggedWebhook", "CallOfferWebhook", "CallRecordingWebhook", "CallRejectWebhook", "CallTerminateWebhook", "ChatChangedWebhook", "ChatPresenceWebhook", "CloudNewsWebhook", "CommunityGroupsWebhook", "ContactAboutWebhook", "ContactBlockedWebhook", "ContactFavoritesWebhook", "ContactNumberChangedWebhook", "ContactOptedInWebhook", "ContactOptedOutWebhook", "ContactPhoneNoteWebhook", "ContactPictureWebhook", "ContactUnblockedWebhook", "DeviceConnectedWebhook", "DeviceCreatedWebhook", "DeviceDisconnectedWebhook", "DeviceLinkFailedWebhook", "DeviceLoggedOutWebhook", "DeviceOutdatedWebhook", "DevicePasskeyWebhook", "DeviceQrWebhook", "DeviceQrExpiredWebhook", "DeviceReachoutTimelockWebhook", "DeviceRemovedWebhook", "DeviceSelfTestWebhook", "DeviceTemporaryBanWebhook", "FollowUpAnsweredWebhook", "FollowUpEndedWebhook", "GroupInfoWebhook", "GroupJoinedWebhook", "GroupParticipantsWebhook", "HistoryFailedWebhook", "HistoryReceivedWebhook", "LabelAssociationWebhook", "LabelEditWebhook", "MessageWebhook", "MessageAckWebhook", "MessageDeletedWebhook", "MessageEditedWebhook", "MessageEventAnswerWebhook", "MessageFailedWebhook", "MessageNeedsApprovalWebhook", "MessagePinnedWebhook", "MessagePollVoteWebhook", "MessageReactionWebhook", "MessageRefusedWebhook", "MessageRevokedWebhook", "MessageSentWebhook", "MessageStarredWebhook", "MessageUnreadableWebhook", "NewsletterMessageWebhook", "PresenceWebhook"]
"What a webhook receives."

_BotsTestChangesHoursRequired = TypedDict("_BotsTestChangesHoursRequired", {"from": "str", "timezone": "str", "until": "str"})


class BotsTestChangesHours(_BotsTestChangesHoursRequired, total=False):
    "Opening hours on the clock of a place."

    days: List[int]
    "0 or 7 is Sunday, 6 is Saturday. Every day when left out."
    outside: bool
    "Turns it around: every time but these hours. For an away message."


class BotsTestChangesListen(TypedDict, total=False):
    "Turns voice messages into text before the bot gets them."

    key: str | None
    "Never shown again. Left out, the key of the bot counts when both are the same server."
    language: str | None
    "Such as `id`. Found by itself when left out."
    model: str | None
    "`whisper-1` when left out."
    url: str | None
    "A server with `/audio/transcriptions`, such as OpenAI, Groq or your own Whisper. `https://api.openai.com/v1` when left out."


class BotsTestChangesNudge(TypedDict, total=False):
    "What happens when the person does not answer."

    after_minutes: int
    tell_bot: str | None
    "Given to the bot as if the person had written it, so that a flow goes on."
    text: str | None
    "Sent to the person."


class BotsTestChangesServicePractice(TypedDict):
    "Lives in the gateway itself and shows what a bot can do. It needs no address and no key."

    type: Literal["practice"]


class _BotsTestChangesServiceHttpRequired(TypedDict):
    type: Literal["http"]
    url: str


class BotsTestChangesServiceHttp(_BotsTestChangesServiceHttpRequired, total=False):
    "Your own program. It gets a POST with the message as JSON, and answers with a text, or with JSON such as `{\"text\": \"Hello\"}` or `{\"messages\": [...]}` with any kind of message in it."

    headers: Dict[str, str]
    key: str | None
    "Sent as `Authorization: Bearer`. Never shown again."


class _BotsTestChangesServiceN8nRequired(TypedDict):
    type: Literal["n8n"]
    url: str


class BotsTestChangesServiceN8n(_BotsTestChangesServiceN8nRequired, total=False):
    "A workflow of n8n: the address of its Chat Trigger or of a Webhook node."

    key: str | None
    "The password for basic authentication, or a bearer token when there is no `user`. Never shown again."
    user: str | None
    "For basic authentication."


class BotsTestChangesServiceTypebot(TypedDict):
    "A flow of Typebot."

    type: Literal["typebot"]
    typebot: str
    "The public name of the flow: the last part of its address."
    url: str
    "Where the viewer of Typebot is, such as `https://typebot.io` or `https://bot.example.com`."


class _BotsTestChangesServiceDifyRequired(TypedDict):
    type: Literal["dify"]
    url: str
    "Such as `https://api.dify.ai/v1`."


class BotsTestChangesServiceDify(_BotsTestChangesServiceDifyRequired, total=False):
    "An app of Dify."

    app: Literal["workflow", "completion"] | Literal["chat"]
    input: str | None
    "The input of a workflow or completion app that takes the message. `query` when left out."
    key: str | None
    "The API key of the app. Never shown again."
    output: str | None
    "The output of a workflow that holds the answer. Its first text when left out."


class _BotsTestChangesServiceFlowiseRequired(TypedDict):
    type: Literal["flowise"]
    url: str
    "The address of the prediction: `https://…/api/v1/prediction/…`."


class BotsTestChangesServiceFlowise(_BotsTestChangesServiceFlowiseRequired, total=False):
    "A chatflow or agentflow of Flowise."

    key: str | None


class _BotsTestChangesServiceOpenaiToolsItemRequired(TypedDict):
    description: str
    "When to use it, for the bot."
    name: str
    "Letters, digits and `_`, such as `find_order`."
    url: str
    "Gets a POST with what the bot filled in and who is writing. Its answer goes to the bot."


class BotsTestChangesServiceOpenaiToolsItem(_BotsTestChangesServiceOpenaiToolsItemRequired, total=False):
    "A question the bot may ask one of your programs."

    headers: Dict[str, str]
    parameters: Dict[str, Any]
    "JSON Schema of what the bot has to fill in."


class _BotsTestChangesServiceOpenaiRequired(TypedDict):
    type: Literal["openai"]


class BotsTestChangesServiceOpenai(_BotsTestChangesServiceOpenaiRequired, total=False):
    "OpenAI, and every server that speaks like it: Azure, Gemini, Groq, Mistral, DeepSeek, OpenRouter, Ollama, vLLM, LM Studio."

    api: Literal["chat"] | Literal["responses"]
    instructions: str
    "Who the bot is and what it knows. Places such as `{{name}}` are filled in."
    key: str | None
    may_call_person: bool
    "Let the bot hand the chat to a person by itself."
    model: str
    more: Dict[str, Any]
    "Sent along with each request, such as `{\"temperature\": 0.3}` or a saved `prompt`."
    remember: int | None
    "How many earlier messages of the conversation it reads each time. 20 when left out."
    tools: List[BotsTestChangesServiceOpenaiToolsItem]
    "What the bot may ask your programs while it thinks of an answer."
    url: str | None
    "`https://api.openai.com/v1` when left out."


class _BotsTestChangesServiceLangflowRequired(TypedDict):
    type: Literal["langflow"]
    url: str
    "The address of the run: `https://…/api/v1/run/…`."


class BotsTestChangesServiceLangflow(_BotsTestChangesServiceLangflowRequired, total=False):
    "A flow of Langflow."

    key: str | None


class _BotsTestChangesServiceA2aRequired(TypedDict):
    type: Literal["a2a"]
    url: str


class BotsTestChangesServiceA2a(_BotsTestChangesServiceA2aRequired, total=False):
    "An agent that speaks the Agent2Agent protocol (A2A), such as one of Evo AI."

    key: str | None
    "Sent as `x-api-key` and as a bearer token. Never shown again."


class _BotsTestChangesServiceDialogflowRequired(TypedDict):
    type: Literal["dialogflow"]


class BotsTestChangesServiceDialogflow(_BotsTestChangesServiceDialogflowRequired, total=False):
    "An agent of Dialogflow, ES or CX."

    agent: str | None
    "For CX: `projects/…/locations/…/agents/…`. Leave it out for ES."
    key: str | None
    "The key file of a service account, as text. Never shown again."
    language: str | None
    "Such as `en` or `id`. `en` when left out."
    url: str | None
    "Another address of the API."


class _BotsTestChangesServiceVoiceflowRequired(TypedDict):
    type: Literal["voiceflow"]


class BotsTestChangesServiceVoiceflow(_BotsTestChangesServiceVoiceflowRequired, total=False):
    "An agent of Voiceflow."

    key: str | None
    url: str | None
    version: str | None
    "`production` when left out."


class BotsTestChangesServiceBotpress(TypedDict):
    "A bot of Botpress, through its Chat integration."

    type: Literal["botpress"]
    url: str
    "The webhook address of the Chat integration: `https://chat.botpress.cloud/…`."


class _BotsTestChangesServiceRasaRequired(TypedDict):
    type: Literal["rasa"]
    url: str
    "Such as `https://rasa.example.com`."


class BotsTestChangesServiceRasa(_BotsTestChangesServiceRasaRequired, total=False):
    "A bot of Rasa, through its REST channel."

    key: str | None
    "The token of the server, when it has one."


class _BotsTestChangesServiceDirectLineRequired(TypedDict):
    type: Literal["direct_line"]


class BotsTestChangesServiceDirectLine(_BotsTestChangesServiceDirectLineRequired, total=False):
    "A bot of the Microsoft Bot Framework or Copilot Studio, through Direct Line."

    key: str | None
    "The secret of the Direct Line channel. Never shown again."
    url: str | None


BotsTestChanges = TypedDict("BotsTestChanges", {"chats": "Literal[\"direct\", \"groups\", \"everywhere\"]", "choices": "Literal[\"list\", \"poll\"] | Literal[\"numbers\"] | Literal[\"buttons\"]", "collect_seconds": "int", "end_mark": "str | None", "ends_after_minutes": "int", "except": "List[str]", "gateway_url": "str | None", "goodbye": "str | None", "hours": "BotsTestChangesHours | None", "listen": "BotsTestChangesListen | None", "match": "Literal[\"starts_with\"] | Literal[\"contains\"] | Literal[\"exact\"] | Literal[\"pattern\"]", "most_answers_per_hour": "int", "name": "str", "nudge": "BotsTestChangesNudge | None", "on_failure": "str | None", "only": "List[str]", "only_when_named": "bool", "only_when_they_start": "bool", "pause_words": "List[str]", "paused": "bool", "person_mark": "str | None", "person_words": "List[str]", "quiet_minutes_after_person": "int", "reactions": "bool", "restart_after_minutes": "int", "resume_words": "List[str]", "service": "BotsTestChangesServicePractice | BotsTestChangesServiceHttp | BotsTestChangesServiceN8n | BotsTestChangesServiceTypebot | BotsTestChangesServiceDify | BotsTestChangesServiceFlowise | BotsTestChangesServiceOpenai | BotsTestChangesServiceLangflow | BotsTestChangesServiceA2a | BotsTestChangesServiceDialogflow | BotsTestChangesServiceVoiceflow | BotsTestChangesServiceBotpress | BotsTestChangesServiceRasa | BotsTestChangesServiceDirectLine", "split": "bool", "stop_words": "List[str]", "typing": "bool", "typing_seconds": "int", "variables": "Dict[str, Any]", "words": "List[str]"}, total=False)


_BotsUpdateHoursRequired = TypedDict("_BotsUpdateHoursRequired", {"from": "str", "timezone": "str", "until": "str"})


class BotsUpdateHours(_BotsUpdateHoursRequired, total=False):
    "Opening hours on the clock of a place."

    days: List[int]
    "0 or 7 is Sunday, 6 is Saturday. Every day when left out."
    outside: bool
    "Turns it around: every time but these hours. For an away message."


class BotsUpdateListen(TypedDict, total=False):
    "Turns voice messages into text before the bot gets them."

    key: str | None
    "Never shown again. Left out, the key of the bot counts when both are the same server."
    language: str | None
    "Such as `id`. Found by itself when left out."
    model: str | None
    "`whisper-1` when left out."
    url: str | None
    "A server with `/audio/transcriptions`, such as OpenAI, Groq or your own Whisper. `https://api.openai.com/v1` when left out."


class BotsUpdateNudge(TypedDict, total=False):
    "What happens when the person does not answer."

    after_minutes: int
    tell_bot: str | None
    "Given to the bot as if the person had written it, so that a flow goes on."
    text: str | None
    "Sent to the person."


class BotsUpdateServicePractice(TypedDict):
    "Lives in the gateway itself and shows what a bot can do. It needs no address and no key."

    type: Literal["practice"]


class _BotsUpdateServiceHttpRequired(TypedDict):
    type: Literal["http"]
    url: str


class BotsUpdateServiceHttp(_BotsUpdateServiceHttpRequired, total=False):
    "Your own program. It gets a POST with the message as JSON, and answers with a text, or with JSON such as `{\"text\": \"Hello\"}` or `{\"messages\": [...]}` with any kind of message in it."

    headers: Dict[str, str]
    key: str | None
    "Sent as `Authorization: Bearer`. Never shown again."


class _BotsUpdateServiceN8nRequired(TypedDict):
    type: Literal["n8n"]
    url: str


class BotsUpdateServiceN8n(_BotsUpdateServiceN8nRequired, total=False):
    "A workflow of n8n: the address of its Chat Trigger or of a Webhook node."

    key: str | None
    "The password for basic authentication, or a bearer token when there is no `user`. Never shown again."
    user: str | None
    "For basic authentication."


class BotsUpdateServiceTypebot(TypedDict):
    "A flow of Typebot."

    type: Literal["typebot"]
    typebot: str
    "The public name of the flow: the last part of its address."
    url: str
    "Where the viewer of Typebot is, such as `https://typebot.io` or `https://bot.example.com`."


class _BotsUpdateServiceDifyRequired(TypedDict):
    type: Literal["dify"]
    url: str
    "Such as `https://api.dify.ai/v1`."


class BotsUpdateServiceDify(_BotsUpdateServiceDifyRequired, total=False):
    "An app of Dify."

    app: Literal["workflow", "completion"] | Literal["chat"]
    input: str | None
    "The input of a workflow or completion app that takes the message. `query` when left out."
    key: str | None
    "The API key of the app. Never shown again."
    output: str | None
    "The output of a workflow that holds the answer. Its first text when left out."


class _BotsUpdateServiceFlowiseRequired(TypedDict):
    type: Literal["flowise"]
    url: str
    "The address of the prediction: `https://…/api/v1/prediction/…`."


class BotsUpdateServiceFlowise(_BotsUpdateServiceFlowiseRequired, total=False):
    "A chatflow or agentflow of Flowise."

    key: str | None


class _BotsUpdateServiceOpenaiToolsItemRequired(TypedDict):
    description: str
    "When to use it, for the bot."
    name: str
    "Letters, digits and `_`, such as `find_order`."
    url: str
    "Gets a POST with what the bot filled in and who is writing. Its answer goes to the bot."


class BotsUpdateServiceOpenaiToolsItem(_BotsUpdateServiceOpenaiToolsItemRequired, total=False):
    "A question the bot may ask one of your programs."

    headers: Dict[str, str]
    parameters: Dict[str, Any]
    "JSON Schema of what the bot has to fill in."


class _BotsUpdateServiceOpenaiRequired(TypedDict):
    type: Literal["openai"]


class BotsUpdateServiceOpenai(_BotsUpdateServiceOpenaiRequired, total=False):
    "OpenAI, and every server that speaks like it: Azure, Gemini, Groq, Mistral, DeepSeek, OpenRouter, Ollama, vLLM, LM Studio."

    api: Literal["chat"] | Literal["responses"]
    instructions: str
    "Who the bot is and what it knows. Places such as `{{name}}` are filled in."
    key: str | None
    may_call_person: bool
    "Let the bot hand the chat to a person by itself."
    model: str
    more: Dict[str, Any]
    "Sent along with each request, such as `{\"temperature\": 0.3}` or a saved `prompt`."
    remember: int | None
    "How many earlier messages of the conversation it reads each time. 20 when left out."
    tools: List[BotsUpdateServiceOpenaiToolsItem]
    "What the bot may ask your programs while it thinks of an answer."
    url: str | None
    "`https://api.openai.com/v1` when left out."


class _BotsUpdateServiceLangflowRequired(TypedDict):
    type: Literal["langflow"]
    url: str
    "The address of the run: `https://…/api/v1/run/…`."


class BotsUpdateServiceLangflow(_BotsUpdateServiceLangflowRequired, total=False):
    "A flow of Langflow."

    key: str | None


class _BotsUpdateServiceA2aRequired(TypedDict):
    type: Literal["a2a"]
    url: str


class BotsUpdateServiceA2a(_BotsUpdateServiceA2aRequired, total=False):
    "An agent that speaks the Agent2Agent protocol (A2A), such as one of Evo AI."

    key: str | None
    "Sent as `x-api-key` and as a bearer token. Never shown again."


class _BotsUpdateServiceDialogflowRequired(TypedDict):
    type: Literal["dialogflow"]


class BotsUpdateServiceDialogflow(_BotsUpdateServiceDialogflowRequired, total=False):
    "An agent of Dialogflow, ES or CX."

    agent: str | None
    "For CX: `projects/…/locations/…/agents/…`. Leave it out for ES."
    key: str | None
    "The key file of a service account, as text. Never shown again."
    language: str | None
    "Such as `en` or `id`. `en` when left out."
    url: str | None
    "Another address of the API."


class _BotsUpdateServiceVoiceflowRequired(TypedDict):
    type: Literal["voiceflow"]


class BotsUpdateServiceVoiceflow(_BotsUpdateServiceVoiceflowRequired, total=False):
    "An agent of Voiceflow."

    key: str | None
    url: str | None
    version: str | None
    "`production` when left out."


class BotsUpdateServiceBotpress(TypedDict):
    "A bot of Botpress, through its Chat integration."

    type: Literal["botpress"]
    url: str
    "The webhook address of the Chat integration: `https://chat.botpress.cloud/…`."


class _BotsUpdateServiceRasaRequired(TypedDict):
    type: Literal["rasa"]
    url: str
    "Such as `https://rasa.example.com`."


class BotsUpdateServiceRasa(_BotsUpdateServiceRasaRequired, total=False):
    "A bot of Rasa, through its REST channel."

    key: str | None
    "The token of the server, when it has one."


class _BotsUpdateServiceDirectLineRequired(TypedDict):
    type: Literal["direct_line"]


class BotsUpdateServiceDirectLine(_BotsUpdateServiceDirectLineRequired, total=False):
    "A bot of the Microsoft Bot Framework or Copilot Studio, through Direct Line."

    key: str | None
    "The secret of the Direct Line channel. Never shown again."
    url: str | None


class BusinessChangeProductPicturesItem(TypedDict, total=False):
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class CallsAnswerPlay(TypedDict, total=False):
    "A sound file to play, at most 10 minutes."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class CallsPlayFile(TypedDict, total=False):
    "At most 10 minutes. It plays instead of the microphone. Give this or `say`."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class ChannelsSetPicturePicture(TypedDict, total=False):
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class _FollowUpsStartPeopleItemRequired(TypedDict):
    to: str


class FollowUpsStartPeopleItem(_FollowUpsStartPeopleItemRequired, total=False):
    variables: Dict[str, str]
    "Values for the places in the message, such as `{\"name\": \"Ana\"}`."


class _FollowUpsUpdateStepsItemContentTextRequired(TypedDict):
    text: str
    type: Literal["text"]


class FollowUpsUpdateStepsItemContentText(_FollowUpsUpdateStepsItemContentTextRequired, total=False):
    link_preview: bool
    "Show a preview of the first link in the text."


class FollowUpsUpdateStepsItemContentLinkPicture(TypedDict, total=False):
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class _FollowUpsUpdateStepsItemContentLinkRequired(TypedDict):
    type: Literal["link"]
    url: str


class FollowUpsUpdateStepsItemContentLink(_FollowUpsUpdateStepsItemContentLinkRequired, total=False):
    description: str | None
    picture: FollowUpsUpdateStepsItemContentLinkPicture | None
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."
    text: str | None
    "Text above the link."
    title: str | None


class FollowUpsUpdateStepsItemContentImageFile(TypedDict, total=False):
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class _FollowUpsUpdateStepsItemContentImageRequired(TypedDict):
    file: FollowUpsUpdateStepsItemContentImageFile
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."
    type: Literal["image"]


class FollowUpsUpdateStepsItemContentImage(_FollowUpsUpdateStepsItemContentImageRequired, total=False):
    caption: str | None
    compress: bool
    "Shrink it to 1600 pixels first, like the phone app does."
    view_once: bool


class FollowUpsUpdateStepsItemContentVideoFile(TypedDict, total=False):
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class _FollowUpsUpdateStepsItemContentVideoRequired(TypedDict):
    file: FollowUpsUpdateStepsItemContentVideoFile
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."
    type: Literal["video"]


class FollowUpsUpdateStepsItemContentVideo(_FollowUpsUpdateStepsItemContentVideoRequired, total=False):
    caption: str | None
    compress: bool
    "Shrink it to 1280 pixels first, like the phone app does."
    view_once: bool


class FollowUpsUpdateStepsItemContentGifFile(TypedDict, total=False):
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class _FollowUpsUpdateStepsItemContentGifRequired(TypedDict):
    file: FollowUpsUpdateStepsItemContentGifFile
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."
    type: Literal["gif"]


class FollowUpsUpdateStepsItemContentGif(_FollowUpsUpdateStepsItemContentGifRequired, total=False):
    caption: str | None


class FollowUpsUpdateStepsItemContentVideoNoteFile(TypedDict, total=False):
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class FollowUpsUpdateStepsItemContentVideoNote(TypedDict):
    file: FollowUpsUpdateStepsItemContentVideoNoteFile
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."
    type: Literal["video_note"]


class FollowUpsUpdateStepsItemContentVoiceFile(TypedDict, total=False):
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class _FollowUpsUpdateStepsItemContentVoiceRequired(TypedDict):
    file: FollowUpsUpdateStepsItemContentVoiceFile
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."
    type: Literal["voice"]


class FollowUpsUpdateStepsItemContentVoice(_FollowUpsUpdateStepsItemContentVoiceRequired, total=False):
    view_once: bool


class FollowUpsUpdateStepsItemContentAudioFile(TypedDict, total=False):
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class FollowUpsUpdateStepsItemContentAudio(TypedDict):
    file: FollowUpsUpdateStepsItemContentAudioFile
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."
    type: Literal["audio"]


class FollowUpsUpdateStepsItemContentDocumentFile(TypedDict, total=False):
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class _FollowUpsUpdateStepsItemContentDocumentRequired(TypedDict):
    file: FollowUpsUpdateStepsItemContentDocumentFile
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."
    type: Literal["document"]


class FollowUpsUpdateStepsItemContentDocument(_FollowUpsUpdateStepsItemContentDocumentRequired, total=False):
    caption: str | None


class FollowUpsUpdateStepsItemContentStickerFile(TypedDict, total=False):
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class FollowUpsUpdateStepsItemContentSticker(TypedDict):
    file: FollowUpsUpdateStepsItemContentStickerFile
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."
    type: Literal["sticker"]


class FollowUpsUpdateStepsItemContentLocationPicture(TypedDict, total=False):
    "Shown on the message in place of the map."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class _FollowUpsUpdateStepsItemContentLocationRequired(TypedDict):
    latitude: float
    longitude: float
    type: Literal["location"]


class FollowUpsUpdateStepsItemContentLocation(_FollowUpsUpdateStepsItemContentLocationRequired, total=False):
    address: str | None
    name: str | None
    picture: FollowUpsUpdateStepsItemContentLocationPicture | None
    "Shown on the message in place of the map."
    url: str | None


class FollowUpsUpdateStepsItemContentLiveLocationPicture(TypedDict, total=False):
    "Shown on the message in place of the map."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class _FollowUpsUpdateStepsItemContentLiveLocationRequired(TypedDict):
    latitude: float
    longitude: float
    type: Literal["live_location"]


class FollowUpsUpdateStepsItemContentLiveLocation(_FollowUpsUpdateStepsItemContentLiveLocationRequired, total=False):
    accuracy_meters: int | None
    caption: str | None
    heading: int | None
    "Direction in degrees from north."
    picture: FollowUpsUpdateStepsItemContentLiveLocationPicture | None
    "Shown on the message in place of the map."
    sequence: int
    "Counts up with every update of the same live location."
    speed: float | None
    "Meters per second."


class _FollowUpsUpdateStepsItemContentContactsContactsItemRequired(TypedDict):
    name: str


class FollowUpsUpdateStepsItemContentContactsContactsItem(_FollowUpsUpdateStepsItemContentContactsContactsItemRequired, total=False):
    email: str | None
    organization: str | None
    phone: str | None
    "Phone number with country code. The person can then be opened in WhatsApp with one tap."
    url: str | None
    vcard: str | None
    "A complete vCard. It replaces the other fields."


class FollowUpsUpdateStepsItemContentContacts(TypedDict):
    contacts: List[FollowUpsUpdateStepsItemContentContactsContactsItem]
    type: Literal["contacts"]


class _FollowUpsUpdateStepsItemContentPollRequired(TypedDict):
    options: List[str]
    "2 to 12 answers."
    question: str
    type: Literal["poll"]


class FollowUpsUpdateStepsItemContentPoll(_FollowUpsUpdateStepsItemContentPollRequired, total=False):
    choices: int
    "How many answers one person may pick. One when left out."
    ends_at: int | None
    "When the voting ends, in seconds since 1970. A vote after it does not count."
    hidden_voters: bool
    "The people in the chat do not see who voted for what. You still do."


class FollowUpsUpdateStepsItemContentQuiz(TypedDict):
    correct: str
    "The right answer, written exactly like in `options`."
    options: List[str]
    question: str
    type: Literal["quiz"]


class _FollowUpsUpdateStepsItemContentEventPlaceRequired(TypedDict):
    latitude: float
    longitude: float


class FollowUpsUpdateStepsItemContentEventPlace(_FollowUpsUpdateStepsItemContentEventPlaceRequired, total=False):
    address: str | None
    name: str | None


class _FollowUpsUpdateStepsItemContentEventRequired(TypedDict):
    name: str
    starts_at: int
    "Unix time in seconds."
    type: Literal["event"]


class FollowUpsUpdateStepsItemContentEvent(_FollowUpsUpdateStepsItemContentEventRequired, total=False):
    canceled: bool
    "Set when it was called off, which `messages.call_off` does."
    description: str | None
    ends_at: int | None
    extra_guests: bool
    "Let people bring guests."
    join_link: str | None
    place: FollowUpsUpdateStepsItemContentEventPlace | None


class _FollowUpsUpdateStepsItemContentListSectionsItemRowsItemRequired(TypedDict):
    id: str
    "Comes back in the webhook when someone picks this row."
    title: str


class FollowUpsUpdateStepsItemContentListSectionsItemRowsItem(_FollowUpsUpdateStepsItemContentListSectionsItemRowsItemRequired, total=False):
    description: str | None


class _FollowUpsUpdateStepsItemContentListSectionsItemRequired(TypedDict):
    rows: List[FollowUpsUpdateStepsItemContentListSectionsItemRowsItem]


class FollowUpsUpdateStepsItemContentListSectionsItem(_FollowUpsUpdateStepsItemContentListSectionsItemRequired, total=False):
    title: str


class _FollowUpsUpdateStepsItemContentListRequired(TypedDict):
    button: str
    "The text on the button that opens the list."
    sections: List[FollowUpsUpdateStepsItemContentListSectionsItem]
    text: str
    type: Literal["list"]


class FollowUpsUpdateStepsItemContentList(_FollowUpsUpdateStepsItemContentListRequired, total=False):
    footer: str | None
    title: str | None


class FollowUpsUpdateStepsItemContentButtonsButtonsItemReply(TypedDict):
    "Answers with its text. `id` comes back in the webhook."

    id: str
    text: str
    type: Literal["reply"]


class FollowUpsUpdateStepsItemContentButtonsButtonsItemUrl(TypedDict):
    "Opens a web page."

    text: str
    type: Literal["url"]
    url: str


class FollowUpsUpdateStepsItemContentButtonsButtonsItemCall(TypedDict):
    "Calls a phone number."

    phone: str
    text: str
    type: Literal["call"]


class FollowUpsUpdateStepsItemContentButtonsButtonsItemCopy(TypedDict):
    "Copies a code to the clipboard."

    code: str
    text: str
    type: Literal["copy"]


class FollowUpsUpdateStepsItemContentButtonsButtonsItemPix(TypedDict):
    "Pays with Pix, which only phones in Brazil can. It copies the key, and WhatsApp allows no other button beside it."

    key: str
    key_type: Literal["cpf", "cnpj", "email", "phone"] | Literal["random"]
    "What a Pix key is."
    name: str
    "Who gets the money, as people see it."
    type: Literal["pix"]


class FollowUpsUpdateStepsItemContentButtonsButtonsItemOther(TypedDict):
    "Any other button of WhatsApp, by the name and the parameters it has in WhatsApp's protocol."

    name: str
    params: Any
    type: Literal["other"]


class FollowUpsUpdateStepsItemContentButtonsFile(TypedDict, total=False):
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class _FollowUpsUpdateStepsItemContentButtonsRequired(TypedDict):
    buttons: List[FollowUpsUpdateStepsItemContentButtonsButtonsItemReply | FollowUpsUpdateStepsItemContentButtonsButtonsItemUrl | FollowUpsUpdateStepsItemContentButtonsButtonsItemCall | FollowUpsUpdateStepsItemContentButtonsButtonsItemCopy | FollowUpsUpdateStepsItemContentButtonsButtonsItemPix | FollowUpsUpdateStepsItemContentButtonsButtonsItemOther]
    text: str
    type: Literal["buttons"]


class FollowUpsUpdateStepsItemContentButtons(_FollowUpsUpdateStepsItemContentButtonsRequired, total=False):
    file: FollowUpsUpdateStepsItemContentButtonsFile | None
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."
    footer: str | None
    title: str | None


class FollowUpsUpdateStepsItemContentCarouselCardsItemButtonsItemReply(TypedDict):
    "Answers with its text. `id` comes back in the webhook."

    id: str
    text: str
    type: Literal["reply"]


class FollowUpsUpdateStepsItemContentCarouselCardsItemButtonsItemUrl(TypedDict):
    "Opens a web page."

    text: str
    type: Literal["url"]
    url: str


class FollowUpsUpdateStepsItemContentCarouselCardsItemButtonsItemCall(TypedDict):
    "Calls a phone number."

    phone: str
    text: str
    type: Literal["call"]


class FollowUpsUpdateStepsItemContentCarouselCardsItemButtonsItemCopy(TypedDict):
    "Copies a code to the clipboard."

    code: str
    text: str
    type: Literal["copy"]


class FollowUpsUpdateStepsItemContentCarouselCardsItemButtonsItemPix(TypedDict):
    "Pays with Pix, which only phones in Brazil can. It copies the key, and WhatsApp allows no other button beside it."

    key: str
    key_type: Literal["cpf", "cnpj", "email", "phone"] | Literal["random"]
    "What a Pix key is."
    name: str
    "Who gets the money, as people see it."
    type: Literal["pix"]


class FollowUpsUpdateStepsItemContentCarouselCardsItemButtonsItemOther(TypedDict):
    "Any other button of WhatsApp, by the name and the parameters it has in WhatsApp's protocol."

    name: str
    params: Any
    type: Literal["other"]


class FollowUpsUpdateStepsItemContentCarouselCardsItemFile(TypedDict, total=False):
    "An image or a video."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class _FollowUpsUpdateStepsItemContentCarouselCardsItemRequired(TypedDict):
    buttons: List[FollowUpsUpdateStepsItemContentCarouselCardsItemButtonsItemReply | FollowUpsUpdateStepsItemContentCarouselCardsItemButtonsItemUrl | FollowUpsUpdateStepsItemContentCarouselCardsItemButtonsItemCall | FollowUpsUpdateStepsItemContentCarouselCardsItemButtonsItemCopy | FollowUpsUpdateStepsItemContentCarouselCardsItemButtonsItemPix | FollowUpsUpdateStepsItemContentCarouselCardsItemButtonsItemOther]
    file: FollowUpsUpdateStepsItemContentCarouselCardsItemFile
    "An image or a video."
    text: str


class FollowUpsUpdateStepsItemContentCarouselCardsItem(_FollowUpsUpdateStepsItemContentCarouselCardsItemRequired, total=False):
    footer: str | None
    title: str


class _FollowUpsUpdateStepsItemContentCarouselRequired(TypedDict):
    cards: List[FollowUpsUpdateStepsItemContentCarouselCardsItem]
    "2 to 10 cards."
    text: str
    type: Literal["carousel"]


class FollowUpsUpdateStepsItemContentCarousel(_FollowUpsUpdateStepsItemContentCarouselRequired, total=False):
    footer: str | None


class FollowUpsUpdateStepsItemContentProductFile(TypedDict, total=False):
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class _FollowUpsUpdateStepsItemContentProductRequired(TypedDict):
    owner: str
    "The business that owns the catalog."
    product_id: str
    title: str
    type: Literal["product"]


class FollowUpsUpdateStepsItemContentProduct(_FollowUpsUpdateStepsItemContentProductRequired, total=False):
    currency: str | None
    "Three letters, such as `USD`."
    description: str | None
    file: FollowUpsUpdateStepsItemContentProductFile | None
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."
    footer: str | None
    price: float | None
    sale_price: float | None
    "Lower than the price, which is then shown crossed out."
    text: str | None
    url: str | None


class _FollowUpsUpdateStepsItemContentProductsSectionsItemRequired(TypedDict):
    products: List[str]
    "The ids of the products, from `business.products`."


class FollowUpsUpdateStepsItemContentProductsSectionsItem(_FollowUpsUpdateStepsItemContentProductsSectionsItemRequired, total=False):
    "Products of one catalog under one heading."

    title: str


class _FollowUpsUpdateStepsItemContentProductsRequired(TypedDict):
    button: str
    "The text on the button that opens the list."
    owner: str
    "The business that owns the catalog."
    sections: List[FollowUpsUpdateStepsItemContentProductsSectionsItem]
    "At most 30 products in all. The picture of the first one is on the message."
    text: str
    type: Literal["products"]


class FollowUpsUpdateStepsItemContentProducts(_FollowUpsUpdateStepsItemContentProductsRequired, total=False):
    footer: str | None
    title: str | None


class FollowUpsUpdateStepsItemContentCatalogFile(TypedDict, total=False):
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class _FollowUpsUpdateStepsItemContentCatalogRequired(TypedDict):
    owner: str
    "The business that owns the catalog."
    title: str
    type: Literal["catalog"]


class FollowUpsUpdateStepsItemContentCatalog(_FollowUpsUpdateStepsItemContentCatalogRequired, total=False):
    description: str | None
    file: FollowUpsUpdateStepsItemContentCatalogFile | None
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."
    footer: str | None
    text: str | None


class _FollowUpsUpdateStepsItemContentOrderRequired(TypedDict):
    order: str
    "The id of the order."
    token: str
    "Opens the order. WhatsApp makes it together with the id."
    type: Literal["order"]


class FollowUpsUpdateStepsItemContentOrder(_FollowUpsUpdateStepsItemContentOrderRequired, total=False):
    currency: str | None
    items: int | None
    "How many products."
    seller: str | None
    "The business that sells them."
    text: str | None
    title: str | None
    total_1000: int | None
    "The total times 1000."


class _FollowUpsUpdateStepsItemContentBillBillItemsItemRequired(TypedDict):
    name: str
    price: float
    "For one piece."


class FollowUpsUpdateStepsItemContentBillBillItemsItem(_FollowUpsUpdateStepsItemContentBillBillItemsItemRequired, total=False):
    code: str | None
    "Your own code of the product."
    quantity: int
    sale_price: float | None
    "Lower than the price, which is then shown crossed out."


class FollowUpsUpdateStepsItemContentBillBillPayItemPix(TypedDict):
    "A Pix key. The person writes the amount."

    key: str
    key_type: Literal["cpf", "cnpj", "email", "phone"] | Literal["random"]
    "What a Pix key is."
    name: str
    "Who gets the money, as people see it."
    type: Literal["pix"]


class FollowUpsUpdateStepsItemContentBillBillPayItemPixCode(TypedDict):
    "A Pix code that holds the amount, made by your bank."

    code: str
    key: str
    key_type: Literal["cpf", "cnpj", "email", "phone"] | Literal["random"]
    "What a Pix key is."
    name: str
    type: Literal["pix_code"]


class FollowUpsUpdateStepsItemContentBillBillPayItemLink(TypedDict):
    "A web page where people pay."

    type: Literal["link"]
    url: str


class FollowUpsUpdateStepsItemContentBillBillPayItemBoleto(TypedDict):
    "The number of a Brazilian boleto."

    number: str
    type: Literal["boleto"]


class FollowUpsUpdateStepsItemContentBillBillPayItemOther(TypedDict):
    "Any other way, in WhatsApp's own form of `payment_settings`, such as a payment gateway in India."

    settings: Any
    type: Literal["other"]


class _FollowUpsUpdateStepsItemContentBillBillRequired(TypedDict):
    currency: str
    "Three letters, such as `BRL`."
    items: List[FollowUpsUpdateStepsItemContentBillBillItemsItem]
    reference: str
    "Your own number of the order. `messages.send_order_status` names it again."


class FollowUpsUpdateStepsItemContentBillBill(_FollowUpsUpdateStepsItemContentBillBillRequired, total=False):
    digital: bool
    "Nothing has to be delivered."
    discount: float | None
    pay: List[FollowUpsUpdateStepsItemContentBillBillPayItemPix | FollowUpsUpdateStepsItemContentBillBillPayItemPixCode | FollowUpsUpdateStepsItemContentBillBillPayItemLink | FollowUpsUpdateStepsItemContentBillBillPayItemBoleto | FollowUpsUpdateStepsItemContentBillBillPayItemOther]
    "The ways to pay. Without one the bill only shows what was ordered."
    shipping: float | None
    tax: float | None


class FollowUpsUpdateStepsItemContentBillFile(TypedDict, total=False):
    "An image above it."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class _FollowUpsUpdateStepsItemContentBillRequired(TypedDict):
    bill: FollowUpsUpdateStepsItemContentBillBill
    text: str
    type: Literal["bill"]


class FollowUpsUpdateStepsItemContentBill(_FollowUpsUpdateStepsItemContentBillRequired, total=False):
    file: FollowUpsUpdateStepsItemContentBillFile | None
    "An image above it."
    footer: str | None


class _FollowUpsUpdateStepsItemContentOrderStatusRequired(TypedDict):
    reference: str
    "The `reference` of the bill."
    status: Literal["pending", "processing", "partially_shipped", "shipped", "completed", "canceled"]
    "How far an order is."
    text: str
    type: Literal["order_status"]


class FollowUpsUpdateStepsItemContentOrderStatus(_FollowUpsUpdateStepsItemContentOrderStatusRequired, total=False):
    footer: str | None
    note: str | None
    "Why, such as the reason it was cancelled."


class FollowUpsUpdateStepsItemContentInvoiceFile(TypedDict, total=False):
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class _FollowUpsUpdateStepsItemContentInvoiceRequired(TypedDict):
    file: FollowUpsUpdateStepsItemContentInvoiceFile
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."
    type: Literal["invoice"]


class FollowUpsUpdateStepsItemContentInvoice(_FollowUpsUpdateStepsItemContentInvoiceRequired, total=False):
    note: str | None
    token: str | None
    "Your own number of the invoice."


class _FollowUpsUpdateStepsItemContentPaymentRequestRequired(TypedDict):
    amount: float
    currency: str
    "Three letters, such as `INR`."
    type: Literal["payment_request"]


class FollowUpsUpdateStepsItemContentPaymentRequest(_FollowUpsUpdateStepsItemContentPaymentRequestRequired, total=False):
    expires_at: int | None
    "Unix time in seconds."
    note: str | None


class _FollowUpsUpdateStepsItemContentScheduledCallRequired(TypedDict):
    starts_at: int
    "Unix time in seconds."
    title: str
    type: Literal["scheduled_call"]


class FollowUpsUpdateStepsItemContentScheduledCall(_FollowUpsUpdateStepsItemContentScheduledCallRequired, total=False):
    canceled: bool
    "Set when it was called off, which `messages.call_off` does."
    video: bool


class FollowUpsUpdateStepsItemContentChannelInvitePicture(TypedDict, total=False):
    "The picture on the card."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class _FollowUpsUpdateStepsItemContentChannelInviteRequired(TypedDict):
    channel: str
    "A phone number with country code, or a WhatsApp address such as `120363025@g.us`."
    name: str
    type: Literal["channel_invite"]


class FollowUpsUpdateStepsItemContentChannelInvite(_FollowUpsUpdateStepsItemContentChannelInviteRequired, total=False):
    caption: str | None
    picture: FollowUpsUpdateStepsItemContentChannelInvitePicture | None
    "The picture on the card."


class FollowUpsUpdateStepsItemContentRaw(TypedDict):
    message: Any
    "Such as `{\"extendedTextMessage\": {\"text\": \"Hello\"}}`. Bytes are base64. It goes out as it is, without mentions or an answer added."
    type: Literal["raw"]


class _FollowUpsUpdateStepsItemContentGroupInviteRequired(TypedDict):
    code: str
    "The code at the end of the invite link, or the one a group operation returned for this person."
    group: str
    "A phone number with country code, or a WhatsApp address such as `120363025@g.us`."
    name: str
    type: Literal["group_invite"]


class FollowUpsUpdateStepsItemContentGroupInvite(_FollowUpsUpdateStepsItemContentGroupInviteRequired, total=False):
    caption: str | None
    expires_at: int | None


class _FollowUpsUpdateStepsItemContentChannelAdminInviteRequired(TypedDict):
    channel: str
    "A phone number with country code, or a WhatsApp address such as `120363025@g.us`."
    name: str
    type: Literal["channel_admin_invite"]


class FollowUpsUpdateStepsItemContentChannelAdminInvite(_FollowUpsUpdateStepsItemContentChannelAdminInviteRequired, total=False):
    caption: str | None
    expires_at: int | None


class FollowUpsUpdateStepsItemContentAlbumItemsItemFile(TypedDict, total=False):
    "An image or a video."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class _FollowUpsUpdateStepsItemContentAlbumItemsItemRequired(TypedDict):
    file: FollowUpsUpdateStepsItemContentAlbumItemsItemFile
    "An image or a video."


class FollowUpsUpdateStepsItemContentAlbumItemsItem(_FollowUpsUpdateStepsItemContentAlbumItemsItemRequired, total=False):
    caption: str | None


class FollowUpsUpdateStepsItemContentAlbum(TypedDict):
    items: List[FollowUpsUpdateStepsItemContentAlbumItemsItem]
    "2 to 30 images or videos."
    type: Literal["album"]


class FollowUpsUpdateStepsItemContentPhoneRequest(TypedDict):
    type: Literal["phone_request"]


class _FollowUpsUpdateStepsItemContentLocationRequestRequired(TypedDict):
    text: str
    type: Literal["location_request"]


class FollowUpsUpdateStepsItemContentLocationRequest(_FollowUpsUpdateStepsItemContentLocationRequestRequired, total=False):
    footer: str | None


class _FollowUpsUpdateStepsItemContentTemplateRequired(TypedDict):
    language: str
    "The language of the template as Meta writes it, such as `id` or `en_US`."
    name: str
    type: Literal["template"]


class FollowUpsUpdateStepsItemContentTemplate(_FollowUpsUpdateStepsItemContentTemplateRequired, total=False):
    components: List[Any]
    "What fills the blanks, in Meta's own form: `[{\"type\": \"body\", \"parameters\": [{\"type\": \"text\", \"text\": \"Ben\"}]}]`."


class _FollowUpsUpdateStepsItemContentFlowRequired(TypedDict):
    button: str
    "The text on the button that opens the form."
    flow: str
    "The id of the flow, or its name."
    text: str
    type: Literal["flow"]


class FollowUpsUpdateStepsItemContentFlow(_FollowUpsUpdateStepsItemContentFlowRequired, total=False):
    data: Any
    "What the first screen gets to show."
    draft: bool
    "Send a flow that is not published yet, to try it."
    footer: str | None
    screen: str | None
    "The first screen. Without it, the endpoint of the flow is asked."
    title: str | None
    token: str | None
    "Your own word for this one form. It comes back with the answers."


class _FollowUpsUpdateStepsItemContentOtherRequired(TypedDict):
    kind: str
    type: Literal["other"]


class FollowUpsUpdateStepsItemContentOther(_FollowUpsUpdateStepsItemContentOtherRequired, total=False):
    "A message this version cannot describe. Its text, when it has one, is still there."

    text: str | None


class FollowUpsUpdateStepsItemContentUnreadable(TypedDict):
    "A message that came without its words. `reason` is `waiting` when WhatsApp was asked to send it again, `view_once` when it can only be opened on the phone, `phone_only` for other messages that WhatsApp keeps to the phone, and `fault` when it broke WavePost. When the words come later, they take this place."

    reason: str
    type: Literal["unreadable"]


class _FollowUpsUpdateStepsItemContentChoiceRequired(TypedDict):
    id: str
    text: str
    type: Literal["choice"]


_FollowUpsUpdateStepsItemContentChoiceOptional = TypedDict("_FollowUpsUpdateStepsItemContentChoiceOptional", {"description": "str | None", "from": "str"}, total=False)


class FollowUpsUpdateStepsItemContentChoice(_FollowUpsUpdateStepsItemContentChoiceRequired, _FollowUpsUpdateStepsItemContentChoiceOptional):
    pass


class FollowUpsUpdateStepsItem(TypedDict):
    after_seconds: int
    "Seconds after the message before it, or after the start. 86400 is a day."
    content: FollowUpsUpdateStepsItemContentText | FollowUpsUpdateStepsItemContentLink | FollowUpsUpdateStepsItemContentImage | FollowUpsUpdateStepsItemContentVideo | FollowUpsUpdateStepsItemContentGif | FollowUpsUpdateStepsItemContentVideoNote | FollowUpsUpdateStepsItemContentVoice | FollowUpsUpdateStepsItemContentAudio | FollowUpsUpdateStepsItemContentDocument | FollowUpsUpdateStepsItemContentSticker | FollowUpsUpdateStepsItemContentLocation | FollowUpsUpdateStepsItemContentLiveLocation | FollowUpsUpdateStepsItemContentContacts | FollowUpsUpdateStepsItemContentPoll | FollowUpsUpdateStepsItemContentQuiz | FollowUpsUpdateStepsItemContentEvent | FollowUpsUpdateStepsItemContentList | FollowUpsUpdateStepsItemContentButtons | FollowUpsUpdateStepsItemContentCarousel | FollowUpsUpdateStepsItemContentProduct | FollowUpsUpdateStepsItemContentProducts | FollowUpsUpdateStepsItemContentCatalog | FollowUpsUpdateStepsItemContentOrder | FollowUpsUpdateStepsItemContentBill | FollowUpsUpdateStepsItemContentOrderStatus | FollowUpsUpdateStepsItemContentInvoice | FollowUpsUpdateStepsItemContentPaymentRequest | FollowUpsUpdateStepsItemContentScheduledCall | FollowUpsUpdateStepsItemContentChannelInvite | FollowUpsUpdateStepsItemContentRaw | FollowUpsUpdateStepsItemContentGroupInvite | FollowUpsUpdateStepsItemContentChannelAdminInvite | FollowUpsUpdateStepsItemContentAlbum | FollowUpsUpdateStepsItemContentPhoneRequest | FollowUpsUpdateStepsItemContentLocationRequest | FollowUpsUpdateStepsItemContentTemplate | FollowUpsUpdateStepsItemContentFlow | FollowUpsUpdateStepsItemContentOther | FollowUpsUpdateStepsItemContentUnreadable | FollowUpsUpdateStepsItemContentChoice
    "What to send. `{{name}}` becomes the value of the person."


class GroupsSetPicturePicture(TypedDict, total=False):
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class _IncomingUpdateContentTextRequired(TypedDict):
    text: str
    type: Literal["text"]


class IncomingUpdateContentText(_IncomingUpdateContentTextRequired, total=False):
    link_preview: bool
    "Show a preview of the first link in the text."


class IncomingUpdateContentLinkPicture(TypedDict, total=False):
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class _IncomingUpdateContentLinkRequired(TypedDict):
    type: Literal["link"]
    url: str


class IncomingUpdateContentLink(_IncomingUpdateContentLinkRequired, total=False):
    description: str | None
    picture: IncomingUpdateContentLinkPicture | None
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."
    text: str | None
    "Text above the link."
    title: str | None


class IncomingUpdateContentImageFile(TypedDict, total=False):
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class _IncomingUpdateContentImageRequired(TypedDict):
    file: IncomingUpdateContentImageFile
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."
    type: Literal["image"]


class IncomingUpdateContentImage(_IncomingUpdateContentImageRequired, total=False):
    caption: str | None
    compress: bool
    "Shrink it to 1600 pixels first, like the phone app does."
    view_once: bool


class IncomingUpdateContentVideoFile(TypedDict, total=False):
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class _IncomingUpdateContentVideoRequired(TypedDict):
    file: IncomingUpdateContentVideoFile
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."
    type: Literal["video"]


class IncomingUpdateContentVideo(_IncomingUpdateContentVideoRequired, total=False):
    caption: str | None
    compress: bool
    "Shrink it to 1280 pixels first, like the phone app does."
    view_once: bool


class IncomingUpdateContentGifFile(TypedDict, total=False):
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class _IncomingUpdateContentGifRequired(TypedDict):
    file: IncomingUpdateContentGifFile
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."
    type: Literal["gif"]


class IncomingUpdateContentGif(_IncomingUpdateContentGifRequired, total=False):
    caption: str | None


class IncomingUpdateContentVideoNoteFile(TypedDict, total=False):
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class IncomingUpdateContentVideoNote(TypedDict):
    file: IncomingUpdateContentVideoNoteFile
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."
    type: Literal["video_note"]


class IncomingUpdateContentVoiceFile(TypedDict, total=False):
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class _IncomingUpdateContentVoiceRequired(TypedDict):
    file: IncomingUpdateContentVoiceFile
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."
    type: Literal["voice"]


class IncomingUpdateContentVoice(_IncomingUpdateContentVoiceRequired, total=False):
    view_once: bool


class IncomingUpdateContentAudioFile(TypedDict, total=False):
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class IncomingUpdateContentAudio(TypedDict):
    file: IncomingUpdateContentAudioFile
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."
    type: Literal["audio"]


class IncomingUpdateContentDocumentFile(TypedDict, total=False):
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class _IncomingUpdateContentDocumentRequired(TypedDict):
    file: IncomingUpdateContentDocumentFile
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."
    type: Literal["document"]


class IncomingUpdateContentDocument(_IncomingUpdateContentDocumentRequired, total=False):
    caption: str | None


class IncomingUpdateContentStickerFile(TypedDict, total=False):
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class IncomingUpdateContentSticker(TypedDict):
    file: IncomingUpdateContentStickerFile
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."
    type: Literal["sticker"]


class IncomingUpdateContentLocationPicture(TypedDict, total=False):
    "Shown on the message in place of the map."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class _IncomingUpdateContentLocationRequired(TypedDict):
    latitude: float
    longitude: float
    type: Literal["location"]


class IncomingUpdateContentLocation(_IncomingUpdateContentLocationRequired, total=False):
    address: str | None
    name: str | None
    picture: IncomingUpdateContentLocationPicture | None
    "Shown on the message in place of the map."
    url: str | None


class IncomingUpdateContentLiveLocationPicture(TypedDict, total=False):
    "Shown on the message in place of the map."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class _IncomingUpdateContentLiveLocationRequired(TypedDict):
    latitude: float
    longitude: float
    type: Literal["live_location"]


class IncomingUpdateContentLiveLocation(_IncomingUpdateContentLiveLocationRequired, total=False):
    accuracy_meters: int | None
    caption: str | None
    heading: int | None
    "Direction in degrees from north."
    picture: IncomingUpdateContentLiveLocationPicture | None
    "Shown on the message in place of the map."
    sequence: int
    "Counts up with every update of the same live location."
    speed: float | None
    "Meters per second."


class _IncomingUpdateContentContactsContactsItemRequired(TypedDict):
    name: str


class IncomingUpdateContentContactsContactsItem(_IncomingUpdateContentContactsContactsItemRequired, total=False):
    email: str | None
    organization: str | None
    phone: str | None
    "Phone number with country code. The person can then be opened in WhatsApp with one tap."
    url: str | None
    vcard: str | None
    "A complete vCard. It replaces the other fields."


class IncomingUpdateContentContacts(TypedDict):
    contacts: List[IncomingUpdateContentContactsContactsItem]
    type: Literal["contacts"]


class _IncomingUpdateContentPollRequired(TypedDict):
    options: List[str]
    "2 to 12 answers."
    question: str
    type: Literal["poll"]


class IncomingUpdateContentPoll(_IncomingUpdateContentPollRequired, total=False):
    choices: int
    "How many answers one person may pick. One when left out."
    ends_at: int | None
    "When the voting ends, in seconds since 1970. A vote after it does not count."
    hidden_voters: bool
    "The people in the chat do not see who voted for what. You still do."


class IncomingUpdateContentQuiz(TypedDict):
    correct: str
    "The right answer, written exactly like in `options`."
    options: List[str]
    question: str
    type: Literal["quiz"]


class _IncomingUpdateContentEventPlaceRequired(TypedDict):
    latitude: float
    longitude: float


class IncomingUpdateContentEventPlace(_IncomingUpdateContentEventPlaceRequired, total=False):
    address: str | None
    name: str | None


class _IncomingUpdateContentEventRequired(TypedDict):
    name: str
    starts_at: int
    "Unix time in seconds."
    type: Literal["event"]


class IncomingUpdateContentEvent(_IncomingUpdateContentEventRequired, total=False):
    canceled: bool
    "Set when it was called off, which `messages.call_off` does."
    description: str | None
    ends_at: int | None
    extra_guests: bool
    "Let people bring guests."
    join_link: str | None
    place: IncomingUpdateContentEventPlace | None


class _IncomingUpdateContentListSectionsItemRowsItemRequired(TypedDict):
    id: str
    "Comes back in the webhook when someone picks this row."
    title: str


class IncomingUpdateContentListSectionsItemRowsItem(_IncomingUpdateContentListSectionsItemRowsItemRequired, total=False):
    description: str | None


class _IncomingUpdateContentListSectionsItemRequired(TypedDict):
    rows: List[IncomingUpdateContentListSectionsItemRowsItem]


class IncomingUpdateContentListSectionsItem(_IncomingUpdateContentListSectionsItemRequired, total=False):
    title: str


class _IncomingUpdateContentListRequired(TypedDict):
    button: str
    "The text on the button that opens the list."
    sections: List[IncomingUpdateContentListSectionsItem]
    text: str
    type: Literal["list"]


class IncomingUpdateContentList(_IncomingUpdateContentListRequired, total=False):
    footer: str | None
    title: str | None


class IncomingUpdateContentButtonsButtonsItemReply(TypedDict):
    "Answers with its text. `id` comes back in the webhook."

    id: str
    text: str
    type: Literal["reply"]


class IncomingUpdateContentButtonsButtonsItemUrl(TypedDict):
    "Opens a web page."

    text: str
    type: Literal["url"]
    url: str


class IncomingUpdateContentButtonsButtonsItemCall(TypedDict):
    "Calls a phone number."

    phone: str
    text: str
    type: Literal["call"]


class IncomingUpdateContentButtonsButtonsItemCopy(TypedDict):
    "Copies a code to the clipboard."

    code: str
    text: str
    type: Literal["copy"]


class IncomingUpdateContentButtonsButtonsItemPix(TypedDict):
    "Pays with Pix, which only phones in Brazil can. It copies the key, and WhatsApp allows no other button beside it."

    key: str
    key_type: Literal["cpf", "cnpj", "email", "phone"] | Literal["random"]
    "What a Pix key is."
    name: str
    "Who gets the money, as people see it."
    type: Literal["pix"]


class IncomingUpdateContentButtonsButtonsItemOther(TypedDict):
    "Any other button of WhatsApp, by the name and the parameters it has in WhatsApp's protocol."

    name: str
    params: Any
    type: Literal["other"]


class IncomingUpdateContentButtonsFile(TypedDict, total=False):
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class _IncomingUpdateContentButtonsRequired(TypedDict):
    buttons: List[IncomingUpdateContentButtonsButtonsItemReply | IncomingUpdateContentButtonsButtonsItemUrl | IncomingUpdateContentButtonsButtonsItemCall | IncomingUpdateContentButtonsButtonsItemCopy | IncomingUpdateContentButtonsButtonsItemPix | IncomingUpdateContentButtonsButtonsItemOther]
    text: str
    type: Literal["buttons"]


class IncomingUpdateContentButtons(_IncomingUpdateContentButtonsRequired, total=False):
    file: IncomingUpdateContentButtonsFile | None
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."
    footer: str | None
    title: str | None


class IncomingUpdateContentCarouselCardsItemButtonsItemReply(TypedDict):
    "Answers with its text. `id` comes back in the webhook."

    id: str
    text: str
    type: Literal["reply"]


class IncomingUpdateContentCarouselCardsItemButtonsItemUrl(TypedDict):
    "Opens a web page."

    text: str
    type: Literal["url"]
    url: str


class IncomingUpdateContentCarouselCardsItemButtonsItemCall(TypedDict):
    "Calls a phone number."

    phone: str
    text: str
    type: Literal["call"]


class IncomingUpdateContentCarouselCardsItemButtonsItemCopy(TypedDict):
    "Copies a code to the clipboard."

    code: str
    text: str
    type: Literal["copy"]


class IncomingUpdateContentCarouselCardsItemButtonsItemPix(TypedDict):
    "Pays with Pix, which only phones in Brazil can. It copies the key, and WhatsApp allows no other button beside it."

    key: str
    key_type: Literal["cpf", "cnpj", "email", "phone"] | Literal["random"]
    "What a Pix key is."
    name: str
    "Who gets the money, as people see it."
    type: Literal["pix"]


class IncomingUpdateContentCarouselCardsItemButtonsItemOther(TypedDict):
    "Any other button of WhatsApp, by the name and the parameters it has in WhatsApp's protocol."

    name: str
    params: Any
    type: Literal["other"]


class IncomingUpdateContentCarouselCardsItemFile(TypedDict, total=False):
    "An image or a video."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class _IncomingUpdateContentCarouselCardsItemRequired(TypedDict):
    buttons: List[IncomingUpdateContentCarouselCardsItemButtonsItemReply | IncomingUpdateContentCarouselCardsItemButtonsItemUrl | IncomingUpdateContentCarouselCardsItemButtonsItemCall | IncomingUpdateContentCarouselCardsItemButtonsItemCopy | IncomingUpdateContentCarouselCardsItemButtonsItemPix | IncomingUpdateContentCarouselCardsItemButtonsItemOther]
    file: IncomingUpdateContentCarouselCardsItemFile
    "An image or a video."
    text: str


class IncomingUpdateContentCarouselCardsItem(_IncomingUpdateContentCarouselCardsItemRequired, total=False):
    footer: str | None
    title: str


class _IncomingUpdateContentCarouselRequired(TypedDict):
    cards: List[IncomingUpdateContentCarouselCardsItem]
    "2 to 10 cards."
    text: str
    type: Literal["carousel"]


class IncomingUpdateContentCarousel(_IncomingUpdateContentCarouselRequired, total=False):
    footer: str | None


class IncomingUpdateContentProductFile(TypedDict, total=False):
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class _IncomingUpdateContentProductRequired(TypedDict):
    owner: str
    "The business that owns the catalog."
    product_id: str
    title: str
    type: Literal["product"]


class IncomingUpdateContentProduct(_IncomingUpdateContentProductRequired, total=False):
    currency: str | None
    "Three letters, such as `USD`."
    description: str | None
    file: IncomingUpdateContentProductFile | None
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."
    footer: str | None
    price: float | None
    sale_price: float | None
    "Lower than the price, which is then shown crossed out."
    text: str | None
    url: str | None


class _IncomingUpdateContentProductsSectionsItemRequired(TypedDict):
    products: List[str]
    "The ids of the products, from `business.products`."


class IncomingUpdateContentProductsSectionsItem(_IncomingUpdateContentProductsSectionsItemRequired, total=False):
    "Products of one catalog under one heading."

    title: str


class _IncomingUpdateContentProductsRequired(TypedDict):
    button: str
    "The text on the button that opens the list."
    owner: str
    "The business that owns the catalog."
    sections: List[IncomingUpdateContentProductsSectionsItem]
    "At most 30 products in all. The picture of the first one is on the message."
    text: str
    type: Literal["products"]


class IncomingUpdateContentProducts(_IncomingUpdateContentProductsRequired, total=False):
    footer: str | None
    title: str | None


class IncomingUpdateContentCatalogFile(TypedDict, total=False):
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class _IncomingUpdateContentCatalogRequired(TypedDict):
    owner: str
    "The business that owns the catalog."
    title: str
    type: Literal["catalog"]


class IncomingUpdateContentCatalog(_IncomingUpdateContentCatalogRequired, total=False):
    description: str | None
    file: IncomingUpdateContentCatalogFile | None
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."
    footer: str | None
    text: str | None


class _IncomingUpdateContentOrderRequired(TypedDict):
    order: str
    "The id of the order."
    token: str
    "Opens the order. WhatsApp makes it together with the id."
    type: Literal["order"]


class IncomingUpdateContentOrder(_IncomingUpdateContentOrderRequired, total=False):
    currency: str | None
    items: int | None
    "How many products."
    seller: str | None
    "The business that sells them."
    text: str | None
    title: str | None
    total_1000: int | None
    "The total times 1000."


class _IncomingUpdateContentBillBillItemsItemRequired(TypedDict):
    name: str
    price: float
    "For one piece."


class IncomingUpdateContentBillBillItemsItem(_IncomingUpdateContentBillBillItemsItemRequired, total=False):
    code: str | None
    "Your own code of the product."
    quantity: int
    sale_price: float | None
    "Lower than the price, which is then shown crossed out."


class IncomingUpdateContentBillBillPayItemPix(TypedDict):
    "A Pix key. The person writes the amount."

    key: str
    key_type: Literal["cpf", "cnpj", "email", "phone"] | Literal["random"]
    "What a Pix key is."
    name: str
    "Who gets the money, as people see it."
    type: Literal["pix"]


class IncomingUpdateContentBillBillPayItemPixCode(TypedDict):
    "A Pix code that holds the amount, made by your bank."

    code: str
    key: str
    key_type: Literal["cpf", "cnpj", "email", "phone"] | Literal["random"]
    "What a Pix key is."
    name: str
    type: Literal["pix_code"]


class IncomingUpdateContentBillBillPayItemLink(TypedDict):
    "A web page where people pay."

    type: Literal["link"]
    url: str


class IncomingUpdateContentBillBillPayItemBoleto(TypedDict):
    "The number of a Brazilian boleto."

    number: str
    type: Literal["boleto"]


class IncomingUpdateContentBillBillPayItemOther(TypedDict):
    "Any other way, in WhatsApp's own form of `payment_settings`, such as a payment gateway in India."

    settings: Any
    type: Literal["other"]


class _IncomingUpdateContentBillBillRequired(TypedDict):
    currency: str
    "Three letters, such as `BRL`."
    items: List[IncomingUpdateContentBillBillItemsItem]
    reference: str
    "Your own number of the order. `messages.send_order_status` names it again."


class IncomingUpdateContentBillBill(_IncomingUpdateContentBillBillRequired, total=False):
    digital: bool
    "Nothing has to be delivered."
    discount: float | None
    pay: List[IncomingUpdateContentBillBillPayItemPix | IncomingUpdateContentBillBillPayItemPixCode | IncomingUpdateContentBillBillPayItemLink | IncomingUpdateContentBillBillPayItemBoleto | IncomingUpdateContentBillBillPayItemOther]
    "The ways to pay. Without one the bill only shows what was ordered."
    shipping: float | None
    tax: float | None


class IncomingUpdateContentBillFile(TypedDict, total=False):
    "An image above it."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class _IncomingUpdateContentBillRequired(TypedDict):
    bill: IncomingUpdateContentBillBill
    text: str
    type: Literal["bill"]


class IncomingUpdateContentBill(_IncomingUpdateContentBillRequired, total=False):
    file: IncomingUpdateContentBillFile | None
    "An image above it."
    footer: str | None


class _IncomingUpdateContentOrderStatusRequired(TypedDict):
    reference: str
    "The `reference` of the bill."
    status: Literal["pending", "processing", "partially_shipped", "shipped", "completed", "canceled"]
    "How far an order is."
    text: str
    type: Literal["order_status"]


class IncomingUpdateContentOrderStatus(_IncomingUpdateContentOrderStatusRequired, total=False):
    footer: str | None
    note: str | None
    "Why, such as the reason it was cancelled."


class IncomingUpdateContentInvoiceFile(TypedDict, total=False):
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class _IncomingUpdateContentInvoiceRequired(TypedDict):
    file: IncomingUpdateContentInvoiceFile
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."
    type: Literal["invoice"]


class IncomingUpdateContentInvoice(_IncomingUpdateContentInvoiceRequired, total=False):
    note: str | None
    token: str | None
    "Your own number of the invoice."


class _IncomingUpdateContentPaymentRequestRequired(TypedDict):
    amount: float
    currency: str
    "Three letters, such as `INR`."
    type: Literal["payment_request"]


class IncomingUpdateContentPaymentRequest(_IncomingUpdateContentPaymentRequestRequired, total=False):
    expires_at: int | None
    "Unix time in seconds."
    note: str | None


class _IncomingUpdateContentScheduledCallRequired(TypedDict):
    starts_at: int
    "Unix time in seconds."
    title: str
    type: Literal["scheduled_call"]


class IncomingUpdateContentScheduledCall(_IncomingUpdateContentScheduledCallRequired, total=False):
    canceled: bool
    "Set when it was called off, which `messages.call_off` does."
    video: bool


class IncomingUpdateContentChannelInvitePicture(TypedDict, total=False):
    "The picture on the card."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class _IncomingUpdateContentChannelInviteRequired(TypedDict):
    channel: str
    "A phone number with country code, or a WhatsApp address such as `120363025@g.us`."
    name: str
    type: Literal["channel_invite"]


class IncomingUpdateContentChannelInvite(_IncomingUpdateContentChannelInviteRequired, total=False):
    caption: str | None
    picture: IncomingUpdateContentChannelInvitePicture | None
    "The picture on the card."


class IncomingUpdateContentRaw(TypedDict):
    message: Any
    "Such as `{\"extendedTextMessage\": {\"text\": \"Hello\"}}`. Bytes are base64. It goes out as it is, without mentions or an answer added."
    type: Literal["raw"]


class _IncomingUpdateContentGroupInviteRequired(TypedDict):
    code: str
    "The code at the end of the invite link, or the one a group operation returned for this person."
    group: str
    "A phone number with country code, or a WhatsApp address such as `120363025@g.us`."
    name: str
    type: Literal["group_invite"]


class IncomingUpdateContentGroupInvite(_IncomingUpdateContentGroupInviteRequired, total=False):
    caption: str | None
    expires_at: int | None


class _IncomingUpdateContentChannelAdminInviteRequired(TypedDict):
    channel: str
    "A phone number with country code, or a WhatsApp address such as `120363025@g.us`."
    name: str
    type: Literal["channel_admin_invite"]


class IncomingUpdateContentChannelAdminInvite(_IncomingUpdateContentChannelAdminInviteRequired, total=False):
    caption: str | None
    expires_at: int | None


class IncomingUpdateContentAlbumItemsItemFile(TypedDict, total=False):
    "An image or a video."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class _IncomingUpdateContentAlbumItemsItemRequired(TypedDict):
    file: IncomingUpdateContentAlbumItemsItemFile
    "An image or a video."


class IncomingUpdateContentAlbumItemsItem(_IncomingUpdateContentAlbumItemsItemRequired, total=False):
    caption: str | None


class IncomingUpdateContentAlbum(TypedDict):
    items: List[IncomingUpdateContentAlbumItemsItem]
    "2 to 30 images or videos."
    type: Literal["album"]


class IncomingUpdateContentPhoneRequest(TypedDict):
    type: Literal["phone_request"]


class _IncomingUpdateContentLocationRequestRequired(TypedDict):
    text: str
    type: Literal["location_request"]


class IncomingUpdateContentLocationRequest(_IncomingUpdateContentLocationRequestRequired, total=False):
    footer: str | None


class _IncomingUpdateContentTemplateRequired(TypedDict):
    language: str
    "The language of the template as Meta writes it, such as `id` or `en_US`."
    name: str
    type: Literal["template"]


class IncomingUpdateContentTemplate(_IncomingUpdateContentTemplateRequired, total=False):
    components: List[Any]
    "What fills the blanks, in Meta's own form: `[{\"type\": \"body\", \"parameters\": [{\"type\": \"text\", \"text\": \"Ben\"}]}]`."


class _IncomingUpdateContentFlowRequired(TypedDict):
    button: str
    "The text on the button that opens the form."
    flow: str
    "The id of the flow, or its name."
    text: str
    type: Literal["flow"]


class IncomingUpdateContentFlow(_IncomingUpdateContentFlowRequired, total=False):
    data: Any
    "What the first screen gets to show."
    draft: bool
    "Send a flow that is not published yet, to try it."
    footer: str | None
    screen: str | None
    "The first screen. Without it, the endpoint of the flow is asked."
    title: str | None
    token: str | None
    "Your own word for this one form. It comes back with the answers."


class _IncomingUpdateContentOtherRequired(TypedDict):
    kind: str
    type: Literal["other"]


class IncomingUpdateContentOther(_IncomingUpdateContentOtherRequired, total=False):
    "A message this version cannot describe. Its text, when it has one, is still there."

    text: str | None


class IncomingUpdateContentUnreadable(TypedDict):
    "A message that came without its words. `reason` is `waiting` when WhatsApp was asked to send it again, `view_once` when it can only be opened on the phone, `phone_only` for other messages that WhatsApp keeps to the phone, and `fault` when it broke WavePost. When the words come later, they take this place."

    reason: str
    type: Literal["unreadable"]


class _IncomingUpdateContentChoiceRequired(TypedDict):
    id: str
    text: str
    type: Literal["choice"]


_IncomingUpdateContentChoiceOptional = TypedDict("_IncomingUpdateContentChoiceOptional", {"description": "str | None", "from": "str"}, total=False)


class IncomingUpdateContentChoice(_IncomingUpdateContentChoiceRequired, _IncomingUpdateContentChoiceOptional):
    pass


_KeysChangeLimitsHoursRequired = TypedDict("_KeysChangeLimitsHoursRequired", {"from": "str", "timezone": "str", "until": "str"})


class KeysChangeLimitsHours(_KeysChangeLimitsHoursRequired, total=False):
    "The only hours in which it may send."

    days: List[int]
    "0 or 7 is Sunday, 6 is Saturday. Every day when left out."
    outside: bool
    "Turns it around: every time but these hours. For an away message."


class KeysChangeLimits(TypedDict, total=False):
    "An empty object takes the limits away."

    approval: bool
    "Each message waits until a person approves it."
    hours: KeysChangeLimitsHours | None
    "The only hours in which it may send."
    messages_per_day: int | None
    "At most this many messages in 24 hours."
    only_to: List[str]
    "The only people and groups this key may write to. Everyone when left out."


_RulesUpdateHoursRequired = TypedDict("_RulesUpdateHoursRequired", {"from": "str", "timezone": "str", "until": "str"})


class RulesUpdateHours(_RulesUpdateHoursRequired, total=False):
    "Opening hours on the clock of a place."

    days: List[int]
    "0 or 7 is Sunday, 6 is Saturday. Every day when left out."
    outside: bool
    "Turns it around: every time but these hours. For an away message."


class _RulesUpdateReplyTextRequired(TypedDict):
    text: str
    type: Literal["text"]


class RulesUpdateReplyText(_RulesUpdateReplyTextRequired, total=False):
    link_preview: bool
    "Show a preview of the first link in the text."


class RulesUpdateReplyLinkPicture(TypedDict, total=False):
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class _RulesUpdateReplyLinkRequired(TypedDict):
    type: Literal["link"]
    url: str


class RulesUpdateReplyLink(_RulesUpdateReplyLinkRequired, total=False):
    description: str | None
    picture: RulesUpdateReplyLinkPicture | None
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."
    text: str | None
    "Text above the link."
    title: str | None


class RulesUpdateReplyImageFile(TypedDict, total=False):
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class _RulesUpdateReplyImageRequired(TypedDict):
    file: RulesUpdateReplyImageFile
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."
    type: Literal["image"]


class RulesUpdateReplyImage(_RulesUpdateReplyImageRequired, total=False):
    caption: str | None
    compress: bool
    "Shrink it to 1600 pixels first, like the phone app does."
    view_once: bool


class RulesUpdateReplyVideoFile(TypedDict, total=False):
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class _RulesUpdateReplyVideoRequired(TypedDict):
    file: RulesUpdateReplyVideoFile
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."
    type: Literal["video"]


class RulesUpdateReplyVideo(_RulesUpdateReplyVideoRequired, total=False):
    caption: str | None
    compress: bool
    "Shrink it to 1280 pixels first, like the phone app does."
    view_once: bool


class RulesUpdateReplyGifFile(TypedDict, total=False):
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class _RulesUpdateReplyGifRequired(TypedDict):
    file: RulesUpdateReplyGifFile
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."
    type: Literal["gif"]


class RulesUpdateReplyGif(_RulesUpdateReplyGifRequired, total=False):
    caption: str | None


class RulesUpdateReplyVideoNoteFile(TypedDict, total=False):
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class RulesUpdateReplyVideoNote(TypedDict):
    file: RulesUpdateReplyVideoNoteFile
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."
    type: Literal["video_note"]


class RulesUpdateReplyVoiceFile(TypedDict, total=False):
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class _RulesUpdateReplyVoiceRequired(TypedDict):
    file: RulesUpdateReplyVoiceFile
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."
    type: Literal["voice"]


class RulesUpdateReplyVoice(_RulesUpdateReplyVoiceRequired, total=False):
    view_once: bool


class RulesUpdateReplyAudioFile(TypedDict, total=False):
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class RulesUpdateReplyAudio(TypedDict):
    file: RulesUpdateReplyAudioFile
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."
    type: Literal["audio"]


class RulesUpdateReplyDocumentFile(TypedDict, total=False):
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class _RulesUpdateReplyDocumentRequired(TypedDict):
    file: RulesUpdateReplyDocumentFile
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."
    type: Literal["document"]


class RulesUpdateReplyDocument(_RulesUpdateReplyDocumentRequired, total=False):
    caption: str | None


class RulesUpdateReplyStickerFile(TypedDict, total=False):
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class RulesUpdateReplySticker(TypedDict):
    file: RulesUpdateReplyStickerFile
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."
    type: Literal["sticker"]


class RulesUpdateReplyLocationPicture(TypedDict, total=False):
    "Shown on the message in place of the map."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class _RulesUpdateReplyLocationRequired(TypedDict):
    latitude: float
    longitude: float
    type: Literal["location"]


class RulesUpdateReplyLocation(_RulesUpdateReplyLocationRequired, total=False):
    address: str | None
    name: str | None
    picture: RulesUpdateReplyLocationPicture | None
    "Shown on the message in place of the map."
    url: str | None


class RulesUpdateReplyLiveLocationPicture(TypedDict, total=False):
    "Shown on the message in place of the map."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class _RulesUpdateReplyLiveLocationRequired(TypedDict):
    latitude: float
    longitude: float
    type: Literal["live_location"]


class RulesUpdateReplyLiveLocation(_RulesUpdateReplyLiveLocationRequired, total=False):
    accuracy_meters: int | None
    caption: str | None
    heading: int | None
    "Direction in degrees from north."
    picture: RulesUpdateReplyLiveLocationPicture | None
    "Shown on the message in place of the map."
    sequence: int
    "Counts up with every update of the same live location."
    speed: float | None
    "Meters per second."


class _RulesUpdateReplyContactsContactsItemRequired(TypedDict):
    name: str


class RulesUpdateReplyContactsContactsItem(_RulesUpdateReplyContactsContactsItemRequired, total=False):
    email: str | None
    organization: str | None
    phone: str | None
    "Phone number with country code. The person can then be opened in WhatsApp with one tap."
    url: str | None
    vcard: str | None
    "A complete vCard. It replaces the other fields."


class RulesUpdateReplyContacts(TypedDict):
    contacts: List[RulesUpdateReplyContactsContactsItem]
    type: Literal["contacts"]


class _RulesUpdateReplyPollRequired(TypedDict):
    options: List[str]
    "2 to 12 answers."
    question: str
    type: Literal["poll"]


class RulesUpdateReplyPoll(_RulesUpdateReplyPollRequired, total=False):
    choices: int
    "How many answers one person may pick. One when left out."
    ends_at: int | None
    "When the voting ends, in seconds since 1970. A vote after it does not count."
    hidden_voters: bool
    "The people in the chat do not see who voted for what. You still do."


class RulesUpdateReplyQuiz(TypedDict):
    correct: str
    "The right answer, written exactly like in `options`."
    options: List[str]
    question: str
    type: Literal["quiz"]


class _RulesUpdateReplyEventPlaceRequired(TypedDict):
    latitude: float
    longitude: float


class RulesUpdateReplyEventPlace(_RulesUpdateReplyEventPlaceRequired, total=False):
    address: str | None
    name: str | None


class _RulesUpdateReplyEventRequired(TypedDict):
    name: str
    starts_at: int
    "Unix time in seconds."
    type: Literal["event"]


class RulesUpdateReplyEvent(_RulesUpdateReplyEventRequired, total=False):
    canceled: bool
    "Set when it was called off, which `messages.call_off` does."
    description: str | None
    ends_at: int | None
    extra_guests: bool
    "Let people bring guests."
    join_link: str | None
    place: RulesUpdateReplyEventPlace | None


class _RulesUpdateReplyListSectionsItemRowsItemRequired(TypedDict):
    id: str
    "Comes back in the webhook when someone picks this row."
    title: str


class RulesUpdateReplyListSectionsItemRowsItem(_RulesUpdateReplyListSectionsItemRowsItemRequired, total=False):
    description: str | None


class _RulesUpdateReplyListSectionsItemRequired(TypedDict):
    rows: List[RulesUpdateReplyListSectionsItemRowsItem]


class RulesUpdateReplyListSectionsItem(_RulesUpdateReplyListSectionsItemRequired, total=False):
    title: str


class _RulesUpdateReplyListRequired(TypedDict):
    button: str
    "The text on the button that opens the list."
    sections: List[RulesUpdateReplyListSectionsItem]
    text: str
    type: Literal["list"]


class RulesUpdateReplyList(_RulesUpdateReplyListRequired, total=False):
    footer: str | None
    title: str | None


class RulesUpdateReplyButtonsButtonsItemReply(TypedDict):
    "Answers with its text. `id` comes back in the webhook."

    id: str
    text: str
    type: Literal["reply"]


class RulesUpdateReplyButtonsButtonsItemUrl(TypedDict):
    "Opens a web page."

    text: str
    type: Literal["url"]
    url: str


class RulesUpdateReplyButtonsButtonsItemCall(TypedDict):
    "Calls a phone number."

    phone: str
    text: str
    type: Literal["call"]


class RulesUpdateReplyButtonsButtonsItemCopy(TypedDict):
    "Copies a code to the clipboard."

    code: str
    text: str
    type: Literal["copy"]


class RulesUpdateReplyButtonsButtonsItemPix(TypedDict):
    "Pays with Pix, which only phones in Brazil can. It copies the key, and WhatsApp allows no other button beside it."

    key: str
    key_type: Literal["cpf", "cnpj", "email", "phone"] | Literal["random"]
    "What a Pix key is."
    name: str
    "Who gets the money, as people see it."
    type: Literal["pix"]


class RulesUpdateReplyButtonsButtonsItemOther(TypedDict):
    "Any other button of WhatsApp, by the name and the parameters it has in WhatsApp's protocol."

    name: str
    params: Any
    type: Literal["other"]


class RulesUpdateReplyButtonsFile(TypedDict, total=False):
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class _RulesUpdateReplyButtonsRequired(TypedDict):
    buttons: List[RulesUpdateReplyButtonsButtonsItemReply | RulesUpdateReplyButtonsButtonsItemUrl | RulesUpdateReplyButtonsButtonsItemCall | RulesUpdateReplyButtonsButtonsItemCopy | RulesUpdateReplyButtonsButtonsItemPix | RulesUpdateReplyButtonsButtonsItemOther]
    text: str
    type: Literal["buttons"]


class RulesUpdateReplyButtons(_RulesUpdateReplyButtonsRequired, total=False):
    file: RulesUpdateReplyButtonsFile | None
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."
    footer: str | None
    title: str | None


class RulesUpdateReplyCarouselCardsItemButtonsItemReply(TypedDict):
    "Answers with its text. `id` comes back in the webhook."

    id: str
    text: str
    type: Literal["reply"]


class RulesUpdateReplyCarouselCardsItemButtonsItemUrl(TypedDict):
    "Opens a web page."

    text: str
    type: Literal["url"]
    url: str


class RulesUpdateReplyCarouselCardsItemButtonsItemCall(TypedDict):
    "Calls a phone number."

    phone: str
    text: str
    type: Literal["call"]


class RulesUpdateReplyCarouselCardsItemButtonsItemCopy(TypedDict):
    "Copies a code to the clipboard."

    code: str
    text: str
    type: Literal["copy"]


class RulesUpdateReplyCarouselCardsItemButtonsItemPix(TypedDict):
    "Pays with Pix, which only phones in Brazil can. It copies the key, and WhatsApp allows no other button beside it."

    key: str
    key_type: Literal["cpf", "cnpj", "email", "phone"] | Literal["random"]
    "What a Pix key is."
    name: str
    "Who gets the money, as people see it."
    type: Literal["pix"]


class RulesUpdateReplyCarouselCardsItemButtonsItemOther(TypedDict):
    "Any other button of WhatsApp, by the name and the parameters it has in WhatsApp's protocol."

    name: str
    params: Any
    type: Literal["other"]


class RulesUpdateReplyCarouselCardsItemFile(TypedDict, total=False):
    "An image or a video."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class _RulesUpdateReplyCarouselCardsItemRequired(TypedDict):
    buttons: List[RulesUpdateReplyCarouselCardsItemButtonsItemReply | RulesUpdateReplyCarouselCardsItemButtonsItemUrl | RulesUpdateReplyCarouselCardsItemButtonsItemCall | RulesUpdateReplyCarouselCardsItemButtonsItemCopy | RulesUpdateReplyCarouselCardsItemButtonsItemPix | RulesUpdateReplyCarouselCardsItemButtonsItemOther]
    file: RulesUpdateReplyCarouselCardsItemFile
    "An image or a video."
    text: str


class RulesUpdateReplyCarouselCardsItem(_RulesUpdateReplyCarouselCardsItemRequired, total=False):
    footer: str | None
    title: str


class _RulesUpdateReplyCarouselRequired(TypedDict):
    cards: List[RulesUpdateReplyCarouselCardsItem]
    "2 to 10 cards."
    text: str
    type: Literal["carousel"]


class RulesUpdateReplyCarousel(_RulesUpdateReplyCarouselRequired, total=False):
    footer: str | None


class RulesUpdateReplyProductFile(TypedDict, total=False):
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class _RulesUpdateReplyProductRequired(TypedDict):
    owner: str
    "The business that owns the catalog."
    product_id: str
    title: str
    type: Literal["product"]


class RulesUpdateReplyProduct(_RulesUpdateReplyProductRequired, total=False):
    currency: str | None
    "Three letters, such as `USD`."
    description: str | None
    file: RulesUpdateReplyProductFile | None
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."
    footer: str | None
    price: float | None
    sale_price: float | None
    "Lower than the price, which is then shown crossed out."
    text: str | None
    url: str | None


class _RulesUpdateReplyProductsSectionsItemRequired(TypedDict):
    products: List[str]
    "The ids of the products, from `business.products`."


class RulesUpdateReplyProductsSectionsItem(_RulesUpdateReplyProductsSectionsItemRequired, total=False):
    "Products of one catalog under one heading."

    title: str


class _RulesUpdateReplyProductsRequired(TypedDict):
    button: str
    "The text on the button that opens the list."
    owner: str
    "The business that owns the catalog."
    sections: List[RulesUpdateReplyProductsSectionsItem]
    "At most 30 products in all. The picture of the first one is on the message."
    text: str
    type: Literal["products"]


class RulesUpdateReplyProducts(_RulesUpdateReplyProductsRequired, total=False):
    footer: str | None
    title: str | None


class RulesUpdateReplyCatalogFile(TypedDict, total=False):
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class _RulesUpdateReplyCatalogRequired(TypedDict):
    owner: str
    "The business that owns the catalog."
    title: str
    type: Literal["catalog"]


class RulesUpdateReplyCatalog(_RulesUpdateReplyCatalogRequired, total=False):
    description: str | None
    file: RulesUpdateReplyCatalogFile | None
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."
    footer: str | None
    text: str | None


class _RulesUpdateReplyOrderRequired(TypedDict):
    order: str
    "The id of the order."
    token: str
    "Opens the order. WhatsApp makes it together with the id."
    type: Literal["order"]


class RulesUpdateReplyOrder(_RulesUpdateReplyOrderRequired, total=False):
    currency: str | None
    items: int | None
    "How many products."
    seller: str | None
    "The business that sells them."
    text: str | None
    title: str | None
    total_1000: int | None
    "The total times 1000."


class _RulesUpdateReplyBillBillItemsItemRequired(TypedDict):
    name: str
    price: float
    "For one piece."


class RulesUpdateReplyBillBillItemsItem(_RulesUpdateReplyBillBillItemsItemRequired, total=False):
    code: str | None
    "Your own code of the product."
    quantity: int
    sale_price: float | None
    "Lower than the price, which is then shown crossed out."


class RulesUpdateReplyBillBillPayItemPix(TypedDict):
    "A Pix key. The person writes the amount."

    key: str
    key_type: Literal["cpf", "cnpj", "email", "phone"] | Literal["random"]
    "What a Pix key is."
    name: str
    "Who gets the money, as people see it."
    type: Literal["pix"]


class RulesUpdateReplyBillBillPayItemPixCode(TypedDict):
    "A Pix code that holds the amount, made by your bank."

    code: str
    key: str
    key_type: Literal["cpf", "cnpj", "email", "phone"] | Literal["random"]
    "What a Pix key is."
    name: str
    type: Literal["pix_code"]


class RulesUpdateReplyBillBillPayItemLink(TypedDict):
    "A web page where people pay."

    type: Literal["link"]
    url: str


class RulesUpdateReplyBillBillPayItemBoleto(TypedDict):
    "The number of a Brazilian boleto."

    number: str
    type: Literal["boleto"]


class RulesUpdateReplyBillBillPayItemOther(TypedDict):
    "Any other way, in WhatsApp's own form of `payment_settings`, such as a payment gateway in India."

    settings: Any
    type: Literal["other"]


class _RulesUpdateReplyBillBillRequired(TypedDict):
    currency: str
    "Three letters, such as `BRL`."
    items: List[RulesUpdateReplyBillBillItemsItem]
    reference: str
    "Your own number of the order. `messages.send_order_status` names it again."


class RulesUpdateReplyBillBill(_RulesUpdateReplyBillBillRequired, total=False):
    digital: bool
    "Nothing has to be delivered."
    discount: float | None
    pay: List[RulesUpdateReplyBillBillPayItemPix | RulesUpdateReplyBillBillPayItemPixCode | RulesUpdateReplyBillBillPayItemLink | RulesUpdateReplyBillBillPayItemBoleto | RulesUpdateReplyBillBillPayItemOther]
    "The ways to pay. Without one the bill only shows what was ordered."
    shipping: float | None
    tax: float | None


class RulesUpdateReplyBillFile(TypedDict, total=False):
    "An image above it."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class _RulesUpdateReplyBillRequired(TypedDict):
    bill: RulesUpdateReplyBillBill
    text: str
    type: Literal["bill"]


class RulesUpdateReplyBill(_RulesUpdateReplyBillRequired, total=False):
    file: RulesUpdateReplyBillFile | None
    "An image above it."
    footer: str | None


class _RulesUpdateReplyOrderStatusRequired(TypedDict):
    reference: str
    "The `reference` of the bill."
    status: Literal["pending", "processing", "partially_shipped", "shipped", "completed", "canceled"]
    "How far an order is."
    text: str
    type: Literal["order_status"]


class RulesUpdateReplyOrderStatus(_RulesUpdateReplyOrderStatusRequired, total=False):
    footer: str | None
    note: str | None
    "Why, such as the reason it was cancelled."


class RulesUpdateReplyInvoiceFile(TypedDict, total=False):
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class _RulesUpdateReplyInvoiceRequired(TypedDict):
    file: RulesUpdateReplyInvoiceFile
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."
    type: Literal["invoice"]


class RulesUpdateReplyInvoice(_RulesUpdateReplyInvoiceRequired, total=False):
    note: str | None
    token: str | None
    "Your own number of the invoice."


class _RulesUpdateReplyPaymentRequestRequired(TypedDict):
    amount: float
    currency: str
    "Three letters, such as `INR`."
    type: Literal["payment_request"]


class RulesUpdateReplyPaymentRequest(_RulesUpdateReplyPaymentRequestRequired, total=False):
    expires_at: int | None
    "Unix time in seconds."
    note: str | None


class _RulesUpdateReplyScheduledCallRequired(TypedDict):
    starts_at: int
    "Unix time in seconds."
    title: str
    type: Literal["scheduled_call"]


class RulesUpdateReplyScheduledCall(_RulesUpdateReplyScheduledCallRequired, total=False):
    canceled: bool
    "Set when it was called off, which `messages.call_off` does."
    video: bool


class RulesUpdateReplyChannelInvitePicture(TypedDict, total=False):
    "The picture on the card."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class _RulesUpdateReplyChannelInviteRequired(TypedDict):
    channel: str
    "A phone number with country code, or a WhatsApp address such as `120363025@g.us`."
    name: str
    type: Literal["channel_invite"]


class RulesUpdateReplyChannelInvite(_RulesUpdateReplyChannelInviteRequired, total=False):
    caption: str | None
    picture: RulesUpdateReplyChannelInvitePicture | None
    "The picture on the card."


class RulesUpdateReplyRaw(TypedDict):
    message: Any
    "Such as `{\"extendedTextMessage\": {\"text\": \"Hello\"}}`. Bytes are base64. It goes out as it is, without mentions or an answer added."
    type: Literal["raw"]


class _RulesUpdateReplyGroupInviteRequired(TypedDict):
    code: str
    "The code at the end of the invite link, or the one a group operation returned for this person."
    group: str
    "A phone number with country code, or a WhatsApp address such as `120363025@g.us`."
    name: str
    type: Literal["group_invite"]


class RulesUpdateReplyGroupInvite(_RulesUpdateReplyGroupInviteRequired, total=False):
    caption: str | None
    expires_at: int | None


class _RulesUpdateReplyChannelAdminInviteRequired(TypedDict):
    channel: str
    "A phone number with country code, or a WhatsApp address such as `120363025@g.us`."
    name: str
    type: Literal["channel_admin_invite"]


class RulesUpdateReplyChannelAdminInvite(_RulesUpdateReplyChannelAdminInviteRequired, total=False):
    caption: str | None
    expires_at: int | None


class RulesUpdateReplyAlbumItemsItemFile(TypedDict, total=False):
    "An image or a video."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class _RulesUpdateReplyAlbumItemsItemRequired(TypedDict):
    file: RulesUpdateReplyAlbumItemsItemFile
    "An image or a video."


class RulesUpdateReplyAlbumItemsItem(_RulesUpdateReplyAlbumItemsItemRequired, total=False):
    caption: str | None


class RulesUpdateReplyAlbum(TypedDict):
    items: List[RulesUpdateReplyAlbumItemsItem]
    "2 to 30 images or videos."
    type: Literal["album"]


class RulesUpdateReplyPhoneRequest(TypedDict):
    type: Literal["phone_request"]


class _RulesUpdateReplyLocationRequestRequired(TypedDict):
    text: str
    type: Literal["location_request"]


class RulesUpdateReplyLocationRequest(_RulesUpdateReplyLocationRequestRequired, total=False):
    footer: str | None


class _RulesUpdateReplyTemplateRequired(TypedDict):
    language: str
    "The language of the template as Meta writes it, such as `id` or `en_US`."
    name: str
    type: Literal["template"]


class RulesUpdateReplyTemplate(_RulesUpdateReplyTemplateRequired, total=False):
    components: List[Any]
    "What fills the blanks, in Meta's own form: `[{\"type\": \"body\", \"parameters\": [{\"type\": \"text\", \"text\": \"Ben\"}]}]`."


class _RulesUpdateReplyFlowRequired(TypedDict):
    button: str
    "The text on the button that opens the form."
    flow: str
    "The id of the flow, or its name."
    text: str
    type: Literal["flow"]


class RulesUpdateReplyFlow(_RulesUpdateReplyFlowRequired, total=False):
    data: Any
    "What the first screen gets to show."
    draft: bool
    "Send a flow that is not published yet, to try it."
    footer: str | None
    screen: str | None
    "The first screen. Without it, the endpoint of the flow is asked."
    title: str | None
    token: str | None
    "Your own word for this one form. It comes back with the answers."


class _RulesUpdateReplyOtherRequired(TypedDict):
    kind: str
    type: Literal["other"]


class RulesUpdateReplyOther(_RulesUpdateReplyOtherRequired, total=False):
    "A message this version cannot describe. Its text, when it has one, is still there."

    text: str | None


class RulesUpdateReplyUnreadable(TypedDict):
    "A message that came without its words. `reason` is `waiting` when WhatsApp was asked to send it again, `view_once` when it can only be opened on the phone, `phone_only` for other messages that WhatsApp keeps to the phone, and `fault` when it broke WavePost. When the words come later, they take this place."

    reason: str
    type: Literal["unreadable"]


class _RulesUpdateReplyChoiceRequired(TypedDict):
    id: str
    text: str
    type: Literal["choice"]


_RulesUpdateReplyChoiceOptional = TypedDict("_RulesUpdateReplyChoiceOptional", {"description": "str | None", "from": "str"}, total=False)


class RulesUpdateReplyChoice(_RulesUpdateReplyChoiceRequired, _RulesUpdateReplyChoiceOptional):
    pass


class _TemplatesSaveContentTextRequired(TypedDict):
    text: str
    type: Literal["text"]


class TemplatesSaveContentText(_TemplatesSaveContentTextRequired, total=False):
    link_preview: bool
    "Show a preview of the first link in the text."


class TemplatesSaveContentLinkPicture(TypedDict, total=False):
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class _TemplatesSaveContentLinkRequired(TypedDict):
    type: Literal["link"]
    url: str


class TemplatesSaveContentLink(_TemplatesSaveContentLinkRequired, total=False):
    description: str | None
    picture: TemplatesSaveContentLinkPicture | None
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."
    text: str | None
    "Text above the link."
    title: str | None


class TemplatesSaveContentImageFile(TypedDict, total=False):
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class _TemplatesSaveContentImageRequired(TypedDict):
    file: TemplatesSaveContentImageFile
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."
    type: Literal["image"]


class TemplatesSaveContentImage(_TemplatesSaveContentImageRequired, total=False):
    caption: str | None
    compress: bool
    "Shrink it to 1600 pixels first, like the phone app does."
    view_once: bool


class TemplatesSaveContentVideoFile(TypedDict, total=False):
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class _TemplatesSaveContentVideoRequired(TypedDict):
    file: TemplatesSaveContentVideoFile
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."
    type: Literal["video"]


class TemplatesSaveContentVideo(_TemplatesSaveContentVideoRequired, total=False):
    caption: str | None
    compress: bool
    "Shrink it to 1280 pixels first, like the phone app does."
    view_once: bool


class TemplatesSaveContentGifFile(TypedDict, total=False):
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class _TemplatesSaveContentGifRequired(TypedDict):
    file: TemplatesSaveContentGifFile
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."
    type: Literal["gif"]


class TemplatesSaveContentGif(_TemplatesSaveContentGifRequired, total=False):
    caption: str | None


class TemplatesSaveContentVideoNoteFile(TypedDict, total=False):
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class TemplatesSaveContentVideoNote(TypedDict):
    file: TemplatesSaveContentVideoNoteFile
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."
    type: Literal["video_note"]


class TemplatesSaveContentVoiceFile(TypedDict, total=False):
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class _TemplatesSaveContentVoiceRequired(TypedDict):
    file: TemplatesSaveContentVoiceFile
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."
    type: Literal["voice"]


class TemplatesSaveContentVoice(_TemplatesSaveContentVoiceRequired, total=False):
    view_once: bool


class TemplatesSaveContentAudioFile(TypedDict, total=False):
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class TemplatesSaveContentAudio(TypedDict):
    file: TemplatesSaveContentAudioFile
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."
    type: Literal["audio"]


class TemplatesSaveContentDocumentFile(TypedDict, total=False):
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class _TemplatesSaveContentDocumentRequired(TypedDict):
    file: TemplatesSaveContentDocumentFile
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."
    type: Literal["document"]


class TemplatesSaveContentDocument(_TemplatesSaveContentDocumentRequired, total=False):
    caption: str | None


class TemplatesSaveContentStickerFile(TypedDict, total=False):
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class TemplatesSaveContentSticker(TypedDict):
    file: TemplatesSaveContentStickerFile
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."
    type: Literal["sticker"]


class TemplatesSaveContentLocationPicture(TypedDict, total=False):
    "Shown on the message in place of the map."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class _TemplatesSaveContentLocationRequired(TypedDict):
    latitude: float
    longitude: float
    type: Literal["location"]


class TemplatesSaveContentLocation(_TemplatesSaveContentLocationRequired, total=False):
    address: str | None
    name: str | None
    picture: TemplatesSaveContentLocationPicture | None
    "Shown on the message in place of the map."
    url: str | None


class TemplatesSaveContentLiveLocationPicture(TypedDict, total=False):
    "Shown on the message in place of the map."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class _TemplatesSaveContentLiveLocationRequired(TypedDict):
    latitude: float
    longitude: float
    type: Literal["live_location"]


class TemplatesSaveContentLiveLocation(_TemplatesSaveContentLiveLocationRequired, total=False):
    accuracy_meters: int | None
    caption: str | None
    heading: int | None
    "Direction in degrees from north."
    picture: TemplatesSaveContentLiveLocationPicture | None
    "Shown on the message in place of the map."
    sequence: int
    "Counts up with every update of the same live location."
    speed: float | None
    "Meters per second."


class _TemplatesSaveContentContactsContactsItemRequired(TypedDict):
    name: str


class TemplatesSaveContentContactsContactsItem(_TemplatesSaveContentContactsContactsItemRequired, total=False):
    email: str | None
    organization: str | None
    phone: str | None
    "Phone number with country code. The person can then be opened in WhatsApp with one tap."
    url: str | None
    vcard: str | None
    "A complete vCard. It replaces the other fields."


class TemplatesSaveContentContacts(TypedDict):
    contacts: List[TemplatesSaveContentContactsContactsItem]
    type: Literal["contacts"]


class _TemplatesSaveContentPollRequired(TypedDict):
    options: List[str]
    "2 to 12 answers."
    question: str
    type: Literal["poll"]


class TemplatesSaveContentPoll(_TemplatesSaveContentPollRequired, total=False):
    choices: int
    "How many answers one person may pick. One when left out."
    ends_at: int | None
    "When the voting ends, in seconds since 1970. A vote after it does not count."
    hidden_voters: bool
    "The people in the chat do not see who voted for what. You still do."


class TemplatesSaveContentQuiz(TypedDict):
    correct: str
    "The right answer, written exactly like in `options`."
    options: List[str]
    question: str
    type: Literal["quiz"]


class _TemplatesSaveContentEventPlaceRequired(TypedDict):
    latitude: float
    longitude: float


class TemplatesSaveContentEventPlace(_TemplatesSaveContentEventPlaceRequired, total=False):
    address: str | None
    name: str | None


class _TemplatesSaveContentEventRequired(TypedDict):
    name: str
    starts_at: int
    "Unix time in seconds."
    type: Literal["event"]


class TemplatesSaveContentEvent(_TemplatesSaveContentEventRequired, total=False):
    canceled: bool
    "Set when it was called off, which `messages.call_off` does."
    description: str | None
    ends_at: int | None
    extra_guests: bool
    "Let people bring guests."
    join_link: str | None
    place: TemplatesSaveContentEventPlace | None


class _TemplatesSaveContentListSectionsItemRowsItemRequired(TypedDict):
    id: str
    "Comes back in the webhook when someone picks this row."
    title: str


class TemplatesSaveContentListSectionsItemRowsItem(_TemplatesSaveContentListSectionsItemRowsItemRequired, total=False):
    description: str | None


class _TemplatesSaveContentListSectionsItemRequired(TypedDict):
    rows: List[TemplatesSaveContentListSectionsItemRowsItem]


class TemplatesSaveContentListSectionsItem(_TemplatesSaveContentListSectionsItemRequired, total=False):
    title: str


class _TemplatesSaveContentListRequired(TypedDict):
    button: str
    "The text on the button that opens the list."
    sections: List[TemplatesSaveContentListSectionsItem]
    text: str
    type: Literal["list"]


class TemplatesSaveContentList(_TemplatesSaveContentListRequired, total=False):
    footer: str | None
    title: str | None


class TemplatesSaveContentButtonsButtonsItemReply(TypedDict):
    "Answers with its text. `id` comes back in the webhook."

    id: str
    text: str
    type: Literal["reply"]


class TemplatesSaveContentButtonsButtonsItemUrl(TypedDict):
    "Opens a web page."

    text: str
    type: Literal["url"]
    url: str


class TemplatesSaveContentButtonsButtonsItemCall(TypedDict):
    "Calls a phone number."

    phone: str
    text: str
    type: Literal["call"]


class TemplatesSaveContentButtonsButtonsItemCopy(TypedDict):
    "Copies a code to the clipboard."

    code: str
    text: str
    type: Literal["copy"]


class TemplatesSaveContentButtonsButtonsItemPix(TypedDict):
    "Pays with Pix, which only phones in Brazil can. It copies the key, and WhatsApp allows no other button beside it."

    key: str
    key_type: Literal["cpf", "cnpj", "email", "phone"] | Literal["random"]
    "What a Pix key is."
    name: str
    "Who gets the money, as people see it."
    type: Literal["pix"]


class TemplatesSaveContentButtonsButtonsItemOther(TypedDict):
    "Any other button of WhatsApp, by the name and the parameters it has in WhatsApp's protocol."

    name: str
    params: Any
    type: Literal["other"]


class TemplatesSaveContentButtonsFile(TypedDict, total=False):
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class _TemplatesSaveContentButtonsRequired(TypedDict):
    buttons: List[TemplatesSaveContentButtonsButtonsItemReply | TemplatesSaveContentButtonsButtonsItemUrl | TemplatesSaveContentButtonsButtonsItemCall | TemplatesSaveContentButtonsButtonsItemCopy | TemplatesSaveContentButtonsButtonsItemPix | TemplatesSaveContentButtonsButtonsItemOther]
    text: str
    type: Literal["buttons"]


class TemplatesSaveContentButtons(_TemplatesSaveContentButtonsRequired, total=False):
    file: TemplatesSaveContentButtonsFile | None
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."
    footer: str | None
    title: str | None


class TemplatesSaveContentCarouselCardsItemButtonsItemReply(TypedDict):
    "Answers with its text. `id` comes back in the webhook."

    id: str
    text: str
    type: Literal["reply"]


class TemplatesSaveContentCarouselCardsItemButtonsItemUrl(TypedDict):
    "Opens a web page."

    text: str
    type: Literal["url"]
    url: str


class TemplatesSaveContentCarouselCardsItemButtonsItemCall(TypedDict):
    "Calls a phone number."

    phone: str
    text: str
    type: Literal["call"]


class TemplatesSaveContentCarouselCardsItemButtonsItemCopy(TypedDict):
    "Copies a code to the clipboard."

    code: str
    text: str
    type: Literal["copy"]


class TemplatesSaveContentCarouselCardsItemButtonsItemPix(TypedDict):
    "Pays with Pix, which only phones in Brazil can. It copies the key, and WhatsApp allows no other button beside it."

    key: str
    key_type: Literal["cpf", "cnpj", "email", "phone"] | Literal["random"]
    "What a Pix key is."
    name: str
    "Who gets the money, as people see it."
    type: Literal["pix"]


class TemplatesSaveContentCarouselCardsItemButtonsItemOther(TypedDict):
    "Any other button of WhatsApp, by the name and the parameters it has in WhatsApp's protocol."

    name: str
    params: Any
    type: Literal["other"]


class TemplatesSaveContentCarouselCardsItemFile(TypedDict, total=False):
    "An image or a video."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class _TemplatesSaveContentCarouselCardsItemRequired(TypedDict):
    buttons: List[TemplatesSaveContentCarouselCardsItemButtonsItemReply | TemplatesSaveContentCarouselCardsItemButtonsItemUrl | TemplatesSaveContentCarouselCardsItemButtonsItemCall | TemplatesSaveContentCarouselCardsItemButtonsItemCopy | TemplatesSaveContentCarouselCardsItemButtonsItemPix | TemplatesSaveContentCarouselCardsItemButtonsItemOther]
    file: TemplatesSaveContentCarouselCardsItemFile
    "An image or a video."
    text: str


class TemplatesSaveContentCarouselCardsItem(_TemplatesSaveContentCarouselCardsItemRequired, total=False):
    footer: str | None
    title: str


class _TemplatesSaveContentCarouselRequired(TypedDict):
    cards: List[TemplatesSaveContentCarouselCardsItem]
    "2 to 10 cards."
    text: str
    type: Literal["carousel"]


class TemplatesSaveContentCarousel(_TemplatesSaveContentCarouselRequired, total=False):
    footer: str | None


class TemplatesSaveContentProductFile(TypedDict, total=False):
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class _TemplatesSaveContentProductRequired(TypedDict):
    owner: str
    "The business that owns the catalog."
    product_id: str
    title: str
    type: Literal["product"]


class TemplatesSaveContentProduct(_TemplatesSaveContentProductRequired, total=False):
    currency: str | None
    "Three letters, such as `USD`."
    description: str | None
    file: TemplatesSaveContentProductFile | None
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."
    footer: str | None
    price: float | None
    sale_price: float | None
    "Lower than the price, which is then shown crossed out."
    text: str | None
    url: str | None


class _TemplatesSaveContentProductsSectionsItemRequired(TypedDict):
    products: List[str]
    "The ids of the products, from `business.products`."


class TemplatesSaveContentProductsSectionsItem(_TemplatesSaveContentProductsSectionsItemRequired, total=False):
    "Products of one catalog under one heading."

    title: str


class _TemplatesSaveContentProductsRequired(TypedDict):
    button: str
    "The text on the button that opens the list."
    owner: str
    "The business that owns the catalog."
    sections: List[TemplatesSaveContentProductsSectionsItem]
    "At most 30 products in all. The picture of the first one is on the message."
    text: str
    type: Literal["products"]


class TemplatesSaveContentProducts(_TemplatesSaveContentProductsRequired, total=False):
    footer: str | None
    title: str | None


class TemplatesSaveContentCatalogFile(TypedDict, total=False):
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class _TemplatesSaveContentCatalogRequired(TypedDict):
    owner: str
    "The business that owns the catalog."
    title: str
    type: Literal["catalog"]


class TemplatesSaveContentCatalog(_TemplatesSaveContentCatalogRequired, total=False):
    description: str | None
    file: TemplatesSaveContentCatalogFile | None
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."
    footer: str | None
    text: str | None


class _TemplatesSaveContentOrderRequired(TypedDict):
    order: str
    "The id of the order."
    token: str
    "Opens the order. WhatsApp makes it together with the id."
    type: Literal["order"]


class TemplatesSaveContentOrder(_TemplatesSaveContentOrderRequired, total=False):
    currency: str | None
    items: int | None
    "How many products."
    seller: str | None
    "The business that sells them."
    text: str | None
    title: str | None
    total_1000: int | None
    "The total times 1000."


class _TemplatesSaveContentBillBillItemsItemRequired(TypedDict):
    name: str
    price: float
    "For one piece."


class TemplatesSaveContentBillBillItemsItem(_TemplatesSaveContentBillBillItemsItemRequired, total=False):
    code: str | None
    "Your own code of the product."
    quantity: int
    sale_price: float | None
    "Lower than the price, which is then shown crossed out."


class TemplatesSaveContentBillBillPayItemPix(TypedDict):
    "A Pix key. The person writes the amount."

    key: str
    key_type: Literal["cpf", "cnpj", "email", "phone"] | Literal["random"]
    "What a Pix key is."
    name: str
    "Who gets the money, as people see it."
    type: Literal["pix"]


class TemplatesSaveContentBillBillPayItemPixCode(TypedDict):
    "A Pix code that holds the amount, made by your bank."

    code: str
    key: str
    key_type: Literal["cpf", "cnpj", "email", "phone"] | Literal["random"]
    "What a Pix key is."
    name: str
    type: Literal["pix_code"]


class TemplatesSaveContentBillBillPayItemLink(TypedDict):
    "A web page where people pay."

    type: Literal["link"]
    url: str


class TemplatesSaveContentBillBillPayItemBoleto(TypedDict):
    "The number of a Brazilian boleto."

    number: str
    type: Literal["boleto"]


class TemplatesSaveContentBillBillPayItemOther(TypedDict):
    "Any other way, in WhatsApp's own form of `payment_settings`, such as a payment gateway in India."

    settings: Any
    type: Literal["other"]


class _TemplatesSaveContentBillBillRequired(TypedDict):
    currency: str
    "Three letters, such as `BRL`."
    items: List[TemplatesSaveContentBillBillItemsItem]
    reference: str
    "Your own number of the order. `messages.send_order_status` names it again."


class TemplatesSaveContentBillBill(_TemplatesSaveContentBillBillRequired, total=False):
    digital: bool
    "Nothing has to be delivered."
    discount: float | None
    pay: List[TemplatesSaveContentBillBillPayItemPix | TemplatesSaveContentBillBillPayItemPixCode | TemplatesSaveContentBillBillPayItemLink | TemplatesSaveContentBillBillPayItemBoleto | TemplatesSaveContentBillBillPayItemOther]
    "The ways to pay. Without one the bill only shows what was ordered."
    shipping: float | None
    tax: float | None


class TemplatesSaveContentBillFile(TypedDict, total=False):
    "An image above it."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class _TemplatesSaveContentBillRequired(TypedDict):
    bill: TemplatesSaveContentBillBill
    text: str
    type: Literal["bill"]


class TemplatesSaveContentBill(_TemplatesSaveContentBillRequired, total=False):
    file: TemplatesSaveContentBillFile | None
    "An image above it."
    footer: str | None


class _TemplatesSaveContentOrderStatusRequired(TypedDict):
    reference: str
    "The `reference` of the bill."
    status: Literal["pending", "processing", "partially_shipped", "shipped", "completed", "canceled"]
    "How far an order is."
    text: str
    type: Literal["order_status"]


class TemplatesSaveContentOrderStatus(_TemplatesSaveContentOrderStatusRequired, total=False):
    footer: str | None
    note: str | None
    "Why, such as the reason it was cancelled."


class TemplatesSaveContentInvoiceFile(TypedDict, total=False):
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class _TemplatesSaveContentInvoiceRequired(TypedDict):
    file: TemplatesSaveContentInvoiceFile
    "A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself."
    type: Literal["invoice"]


class TemplatesSaveContentInvoice(_TemplatesSaveContentInvoiceRequired, total=False):
    note: str | None
    token: str | None
    "Your own number of the invoice."


class _TemplatesSaveContentPaymentRequestRequired(TypedDict):
    amount: float
    currency: str
    "Three letters, such as `INR`."
    type: Literal["payment_request"]


class TemplatesSaveContentPaymentRequest(_TemplatesSaveContentPaymentRequestRequired, total=False):
    expires_at: int | None
    "Unix time in seconds."
    note: str | None


class _TemplatesSaveContentScheduledCallRequired(TypedDict):
    starts_at: int
    "Unix time in seconds."
    title: str
    type: Literal["scheduled_call"]


class TemplatesSaveContentScheduledCall(_TemplatesSaveContentScheduledCallRequired, total=False):
    canceled: bool
    "Set when it was called off, which `messages.call_off` does."
    video: bool


class TemplatesSaveContentChannelInvitePicture(TypedDict, total=False):
    "The picture on the card."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class _TemplatesSaveContentChannelInviteRequired(TypedDict):
    channel: str
    "A phone number with country code, or a WhatsApp address such as `120363025@g.us`."
    name: str
    type: Literal["channel_invite"]


class TemplatesSaveContentChannelInvite(_TemplatesSaveContentChannelInviteRequired, total=False):
    caption: str | None
    picture: TemplatesSaveContentChannelInvitePicture | None
    "The picture on the card."


class TemplatesSaveContentRaw(TypedDict):
    message: Any
    "Such as `{\"extendedTextMessage\": {\"text\": \"Hello\"}}`. Bytes are base64. It goes out as it is, without mentions or an answer added."
    type: Literal["raw"]


class _TemplatesSaveContentGroupInviteRequired(TypedDict):
    code: str
    "The code at the end of the invite link, or the one a group operation returned for this person."
    group: str
    "A phone number with country code, or a WhatsApp address such as `120363025@g.us`."
    name: str
    type: Literal["group_invite"]


class TemplatesSaveContentGroupInvite(_TemplatesSaveContentGroupInviteRequired, total=False):
    caption: str | None
    expires_at: int | None


class _TemplatesSaveContentChannelAdminInviteRequired(TypedDict):
    channel: str
    "A phone number with country code, or a WhatsApp address such as `120363025@g.us`."
    name: str
    type: Literal["channel_admin_invite"]


class TemplatesSaveContentChannelAdminInvite(_TemplatesSaveContentChannelAdminInviteRequired, total=False):
    caption: str | None
    expires_at: int | None


class TemplatesSaveContentAlbumItemsItemFile(TypedDict, total=False):
    "An image or a video."

    base64: str | None
    id: str | None
    mime: str | None
    "Found from the file itself when left out."
    name: str | None
    "The file name people see."
    url: str | None


class _TemplatesSaveContentAlbumItemsItemRequired(TypedDict):
    file: TemplatesSaveContentAlbumItemsItemFile
    "An image or a video."


class TemplatesSaveContentAlbumItemsItem(_TemplatesSaveContentAlbumItemsItemRequired, total=False):
    caption: str | None


class TemplatesSaveContentAlbum(TypedDict):
    items: List[TemplatesSaveContentAlbumItemsItem]
    "2 to 30 images or videos."
    type: Literal["album"]


class TemplatesSaveContentPhoneRequest(TypedDict):
    type: Literal["phone_request"]


class _TemplatesSaveContentLocationRequestRequired(TypedDict):
    text: str
    type: Literal["location_request"]


class TemplatesSaveContentLocationRequest(_TemplatesSaveContentLocationRequestRequired, total=False):
    footer: str | None


class _TemplatesSaveContentTemplateRequired(TypedDict):
    language: str
    "The language of the template as Meta writes it, such as `id` or `en_US`."
    name: str
    type: Literal["template"]


class TemplatesSaveContentTemplate(_TemplatesSaveContentTemplateRequired, total=False):
    components: List[Any]
    "What fills the blanks, in Meta's own form: `[{\"type\": \"body\", \"parameters\": [{\"type\": \"text\", \"text\": \"Ben\"}]}]`."


class _TemplatesSaveContentFlowRequired(TypedDict):
    button: str
    "The text on the button that opens the form."
    flow: str
    "The id of the flow, or its name."
    text: str
    type: Literal["flow"]


class TemplatesSaveContentFlow(_TemplatesSaveContentFlowRequired, total=False):
    data: Any
    "What the first screen gets to show."
    draft: bool
    "Send a flow that is not published yet, to try it."
    footer: str | None
    screen: str | None
    "The first screen. Without it, the endpoint of the flow is asked."
    title: str | None
    token: str | None
    "Your own word for this one form. It comes back with the answers."


class _TemplatesSaveContentOtherRequired(TypedDict):
    kind: str
    type: Literal["other"]


class TemplatesSaveContentOther(_TemplatesSaveContentOtherRequired, total=False):
    "A message this version cannot describe. Its text, when it has one, is still there."

    text: str | None


class TemplatesSaveContentUnreadable(TypedDict):
    "A message that came without its words. `reason` is `waiting` when WhatsApp was asked to send it again, `view_once` when it can only be opened on the phone, `phone_only` for other messages that WhatsApp keeps to the phone, and `fault` when it broke WavePost. When the words come later, they take this place."

    reason: str
    type: Literal["unreadable"]


class _TemplatesSaveContentChoiceRequired(TypedDict):
    id: str
    text: str
    type: Literal["choice"]


_TemplatesSaveContentChoiceOptional = TypedDict("_TemplatesSaveContentChoiceOptional", {"description": "str | None", "from": "str"}, total=False)


class TemplatesSaveContentChoice(_TemplatesSaveContentChoiceRequired, _TemplatesSaveContentChoiceOptional):
    pass

