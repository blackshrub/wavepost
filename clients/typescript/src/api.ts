// Made by clients/make.mjs from /v1/openapi.json. Do not change it by hand.
import type { Options } from './index.js';

/** A setting that has a value, and where it comes from. */
export type Active = {
  /** `environment`, or `file` for the settings file in the data folder and for a secret in a file of its own. */
  from: string;
  name: string;
  /** Nothing for a secret. */
  value: string | null;
};
export type AddProxy = {
  /** Such as `socks5://user:password@host:1080`. */
  address: string;
  /** So many numbers go through it at most, for a provider that allows only some. */
  most?: number | null;
};
/** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
export type Address = string;
/** An invitation to run a channel. Send it with `messages.send_channel_admin_invite`. */
export type AdminInvite = {
  channel: Address;
  expires_at: number | null;
  name: string;
};
export type AlbumItem = {
  caption?: string | null;
  /** An image or a video. */
  file: Media;
};
export type AlbumItemAnswer = {
  caption?: string | null;
  /** An image or a video. */
  file: MediaAnswer;
};
export type AlbumSize = {
  expected_image_count: number;
  expected_video_count: number;
};
export type AllChanged = {
  /** Chats that were changed in this call. */
  changed: number;
  failed: Array<ChatFault>;
  /** Send this as `after` to go on. Empty when no chat is left. */
  next: string | null;
};
export type AllChats = {
  /** The `next` of the answer before. */
  after?: string | null;
  /** Only chats whose newest message is older than this, in unix seconds. */
  before?: number | null;
  /** What happens to each chat. `clear` and `delete` count on all devices of this number and cannot be undone. */
  change: ToAll;
  /** Keep the messages with a star. Only for `clear`. */
  keep_starred?: boolean;
  /** Only `person` or `group` chats. All when left out. */
  kind?: string | null;
};
export type AllFields = {
  fields: Record<string, unknown>;
};
export type AnyGraph = {
  /** The JSON to send. */
  body?: unknown;
  /** The verb of the request. */
  method: GraphVerb;
  /** The path below the version. `{number}`, `{account}` and `{catalog}` stand for the ids of this device, as in `{account}/assigned_users`. */
  path: string;
  /** What stands behind the question mark. */
  query?: Record<string, string>;
};
/** Which bot begins, and with what. */
export type Begin = {
  id: string;
  /** What the bot answers, as if the person had written it. A bot that speaks first needs none. */
  text?: string | null;
  /** Your own values for this conversation. */
  variables?: Record<string, unknown>;
};
export type Bill = {
  /** Three letters, such as `BRL`. */
  currency: string;
  /** Nothing has to be delivered. */
  digital?: boolean;
  discount?: number | null;
  items: Array<BillLine>;
  /** The ways to pay. Without one the bill only shows what was ordered. */
  pay?: Array<Pay>;
  /** Your own number of the order. `messages.send_order_status` names it again. */
  reference: string;
  shipping?: number | null;
  tax?: number | null;
};
export type BillAnswer = {
  /** Three letters, such as `BRL`. */
  currency: string;
  /** Nothing has to be delivered. */
  digital: boolean;
  discount?: number | null;
  items: Array<BillLineAnswer>;
  /** The ways to pay. Without one the bill only shows what was ordered. */
  pay: Array<Pay>;
  /** Your own number of the order. `messages.send_order_status` names it again. */
  reference: string;
  shipping?: number | null;
  tax?: number | null;
};
export type BillLine = {
  /** Your own code of the product. */
  code?: string | null;
  name: string;
  /** For one piece. */
  price: number;
  quantity?: number;
  /** Lower than the price, which is then shown crossed out. */
  sale_price?: number | null;
};
export type BillLineAnswer = {
  /** Your own code of the product. */
  code?: string | null;
  name: string;
  /** For one piece. */
  price: number;
  quantity: number;
  /** Lower than the price, which is then shown crossed out. */
  sale_price?: number | null;
};
export type Blast = {
  content: ContentAnswer;
  counts: Counts;
  created_at: number;
  id: string;
  interval_seconds: number;
  /** Why it stopped by itself, or the last problem. */
  last_error: string | null;
  name: string;
  starts_at: number;
  /** `waiting`, `running`, `paused`, `completed` or `cancelled`. */
  status: string;
  updated_at: number;
};
export type Blocked = {
  blocked_at: number | null;
  id: string;
};
/** A bot of a device. Its keys are never shown. */
export type Bot = {
  /** How many times it answered. */
  answers: number;
  chats: Where;
  choices: Choices;
  /** Wait until the person wrote nothing for so many seconds, and give the bot everything at once. At most 60. */
  collect_seconds: number;
  created_at: number;
  /** Words in an answer of the bot that end the conversation, such as `#end`. The person does not see them. */
  end_mark: string | null;
  /** A conversation ends when nobody wrote for so many minutes. 1440 when left out, 0 means never. */
  ends_after_minutes: number;
  /** Never these people and groups. */
  except: Array<Address>;
  /** Where the bot's program reaches this gateway, such as `https://whatsapp.example.com`. With it the bot gets links to the files people send. They work for a day and need no key. */
  gateway_url: string | null;
  /** Sent when a conversation ends by a word or by silence. */
  goodbye: string | null;
  /** Whether a key for the program is kept here. */
  has_key: boolean;
  hours: HoursAnswer | null;
  id: string;
  last_at: number | null;
  /** What went wrong the last time. Empty again after the next answer. */
  last_error: string | null;
  last_error_at: number | null;
  listen: ListenAnswer | null;
  /** Whether a key for `listen` is kept here. */
  listen_has_key: boolean;
  match: Match;
  /** More answers than this to one chat within an hour look like two robots that talk to each other, and the bot goes quiet there for an hour. 100 when left out, 0 means no limit. */
  most_answers_per_hour: number;
  name: string;
  nudge: NudgeAnswer | null;
  /** Sent when the bot cannot answer. */
  on_failure: string | null;
  /** Only these people and groups. */
  only: Array<Address>;
  /** In a group, answer only when somebody mentions this number or replies to it. */
  only_when_named: boolean;
  /** Stay silent where your side wrote the first message of the last 24 hours. */
  only_when_they_start: boolean;
  /** When your side writes exactly one of these in a chat, the bot is quiet there until it is resumed. */
  pause_words: Array<string>;
  paused: boolean;
  /** Words in an answer of the bot that call a person, such as `#person`. The person does not see them. */
  person_mark: string | null;
  /** Whoever writes exactly one of these gets a person. The bot is quiet from then on. */
  person_words: Array<string>;
  /** So long the bot is quiet in a chat after a person of your side wrote there or was called. 60 when left out, 0 means it goes on at once, -1 means until it is resumed. */
  quiet_minutes_after_person: number;
  /** Give emoji reactions to the bot too. */
  reactions: boolean;
  /** A new conversation starts no sooner than so many minutes after the last one ended. */
  restart_after_minutes: number;
  /** When your side writes exactly one of these in a chat, the bot answers there again. */
  resume_words: Array<string>;
  /** The program that answers. */
  service: ServiceAnswer;
  /** Every paragraph becomes its own message. */
  split: boolean;
  /** Whoever writes exactly one of these ends the conversation. */
  stop_words: Array<string>;
  /** Show "typing" while the bot thinks. */
  typing: boolean;
  /** Show "typing" for so many seconds before each message of the answer. At most 30. */
  typing_seconds: number;
  /** Your own values for the bot, next to what it knows about the person. */
  variables: Record<string, unknown>;
  /** Words that start it. Empty means every message. Bots with words come before bots without. */
  words: Array<string>;
};
export type BucketMetrics = {
  /** Why the last attempt failed. Missing while all is well. */
  error?: string | null;
  /** Files that are only on the disk so far. */
  waiting: number;
};
export type BucketWish = {
  /** The name of the bucket. */
  bucket: string;
  /** The address of the server, such as `https://minio.example.com`. Amazon S3 when left out. */
  endpoint?: string | null;
  /** The name of the bucket always stands in the path of the address. */
  in_path?: boolean;
  /** The id of the access key. */
  key_id: string;
  /** In front of the name of every file, such as `whatsapp/shop`. */
  prefix?: string;
  /** Such as `ap-southeast-3`. Your own server rarely needs one. */
  region?: string | null;
  /** The secret of the access key. Nothing shows it again. */
  secret: string;
};
export type Business = {
  address: string | null;
  categories: Array<Category>;
  description: string | null;
  email: string | null;
  hours: Array<Opening>;
  id: string;
  timezone: string | null;
  websites: Array<string>;
};
/** Put products of this number together under one name. */
export type BusinessAddCollection = {
  /** At most 30 characters. */
  name: string;
  /** The ids of the products. */
  products: Array<string>;
};
/** Add a product to the catalog of this number. The first one makes the catalog too. */
export type BusinessAddProduct = {
  /** The number your business uses for it. No two products share one. */
  code?: string | null;
  /** Three letters, such as `USD`. Needed with a price. */
  currency?: string | null;
  /** The words under the product. */
  description?: string | null;
  /** Keep it in the catalog without showing it to anybody. */
  hidden?: boolean | null;
  /** The name of the product, as customers see it. */
  name: string;
  /** 1 to 10 pictures, the first one is the cover. WhatsApp takes no product without a picture. */
  pictures: Array<Media>;
  /** Such as `12.5`. A product may go without a price. */
  price?: number | null;
  /** The lower price, in the same units as `price`. */
  sale_price?: number | null;
  /** Page of the product in your shop. */
  url?: string | null;
};
/** Change the business profile of this number. Only the fields you send change. */
export type BusinessChange = {
  /** The street and town of the business. */
  address?: string | null;
  /** Whether people can put products in a cart and order them. */
  cart?: boolean | null;
  /** The ids of what kind of business this is, as in `business.get`. */
  categories?: Array<string> | null;
  /** What the business does, as its profile shows it. */
  description?: string | null;
  /** The mail address customers see. */
  email?: string | null;
  /** When the business is open. An empty list takes the hours away. */
  hours?: Array<NewOpening> | null;
  /** A line below the hours, such as "Closed on holidays". */
  hours_note?: string | null;
  /** Degrees north, below zero for south. */
  latitude?: number | null;
  /** Degrees east, below zero for west. */
  longitude?: number | null;
  /** The time zone of the hours, such as `Europe/London`. */
  timezone?: string | null;
  /** The pages of the business. */
  websites?: Array<string> | null;
};
export type Busy = {
  device: string;
  /** A chat, or a person. */
  id: string;
  messages: number;
  name: string | null;
};
export type Button = {
  id: string;
  text: string;
  type: "reply";
} | {
  text: string;
  type: "url";
  url: string;
} | {
  phone: string;
  text: string;
  type: "call";
} | {
  code: string;
  text: string;
  type: "copy";
} | {
  key: string;
  key_type: PixKind;
  /** Who gets the money, as people see it. */
  name: string;
  type: "pix";
} | {
  name: string;
  params: unknown;
  type: "other";
};
export type Call = {
  answered_at: number | null;
  /** WavePost declined it, because the device is set to do that. */
  auto_rejected: boolean;
  /** `incoming` or `outgoing`. */
  direction: string;
  ended_at: number | null;
  /** The other side: who called, or who was called. */
  from: string;
  group: string | null;
  id: string;
  platform: string | null;
  reason: string | null;
  /** The recording, a stored file. */
  recording_id: string | null;
  started_at: number;
  /** `ringing`, `answered`, `declined`, `missed` or `ended`, and `calling` or `unanswered` for an outgoing one. */
  state: string;
  version: string | null;
  video: boolean;
};
/** Make a link that starts a call for whoever opens it. */
export type CallLink = {
  /** A link for calls with pictures. */
  video?: boolean;
};
/** What each side of a recorded call said. */
export type CallWords = {
  /** This number. */
  ours: string;
  /** The other person. */
  theirs: string;
};
export type Calls = {
  /** Newest first. */
  calls: Array<Call>;
  total: number;
};
export type Card = {
  buttons: Array<Button>;
  /** An image or a video. */
  file: Media;
  footer?: string | null;
  text: string;
  title?: string;
};
export type CardAnswer = {
  buttons: Array<Button>;
  /** An image or a video. */
  file: MediaAnswer;
  footer?: string | null;
  text: string;
  title: string;
};
/** What came in with one number. */
export type Carried = {
  files: number;
  id: string;
  messages: number;
  /** Messages that waited when the file was made. They are marked as failed, because they may have gone out since. */
  not_sent: number;
  /** Blasts that ran when the file was made. They are paused. */
  paused_blasts: number;
  phone: string | null;
};
export type Category = {
  id: string;
  name: string;
};
/** What happened to one person in a request about several. */
export type Change = {
  /** WhatsApp's code when it refused: 403 privacy, 408 left recently, 409 already there, 419 group full. */
  error: string | null;
  id: string;
  /** Send this code in a private invitation when the person cannot be added directly. */
  invite_code: string | null;
  invite_expires_at: number | null;
  ok: boolean;
};
export type ChangeSettings = {
  /** Such as `{"WAVEPOST_KEEP_FILES_DAYS": "90"}`. `null` takes a setting away. docs/settings.md lists all of them. */
  settings: Record<string, string | null>;
};
export type ChangeShop = {
  /** People can put products into a cart. */
  is_cart_enabled?: boolean | null;
  /** People see the catalog on the profile. */
  is_catalog_visible?: boolean | null;
};
export type Channel = {
  created_at: number | null;
  description: string | null;
  /** Empty when WhatsApp does not say. */
  followers: number | null;
  id: string;
  link: string | null;
  muted: boolean | null;
  name: string;
  picture_url: string | null;
  /** `owner`, `admin`, `subscriber` or `guest`. */
  role: string | null;
  /** `active`, `suspended` or `geosuspended`. */
  state: string;
  verified: boolean;
};
/** Create a channel. */
export type ChannelCreate = {
  /** What the channel is about. */
  description?: string | null;
  /** The name of the channel. */
  name: string;
};
export type ChannelMessage = {
  forwards: number | null;
  id: string | null;
  kind: string;
  reactions: Array<Count>;
  /** The number other channel operations use to name this message. */
  server_id: number;
  text: string | null;
  timestamp: number;
  views: number | null;
};
export type ChannelTeam = {
  /** Only admins are told. */
  admins: number | null;
  /** Whether posts can show which admin wrote them. */
  names_shown: boolean | null;
  /** The name this number shows as an admin. */
  own_name: string | null;
};
export type Chat = {
  archived: boolean;
  disappearing_seconds: number;
  id: string;
  /** `person`, `group`, `channel` or `list`. */
  kind: string;
  /** The labels of WhatsApp Business on this chat. */
  labels?: Array<OnChat>;
  last_at: number | null;
  /** A bot wrote the newest message. */
  last_by_bot: boolean;
  last_from_me: boolean | null;
  last_kind: string | null;
  /** How far your own newest message is, as in the `state` of a message. */
  last_state?: string | null;
  /** The start of the newest message. A blast does not take the place of what was said before it. */
  last_text: string | null;
  /** -1 for always. */
  muted_until: number | null;
  name: string | null;
  /** With `pictures`: the address of the picture. It works for some days. */
  picture_url?: string | null;
  pinned: boolean;
  unread: number;
  /** Somebody asked for a person, or the bot did, and nobody of your side has written since. */
  waits_for_person: boolean;
};
export type ChatFault = {
  chat: string;
  error: string;
};
export type Chats = {
  /** Pinned chats first, then by the time of the newest message. A blast does not move a chat. */
  chats: Array<Chat>;
  total: number;
};
export type CheckProxy = {
  /** Try this address instead of the one in use. */
  proxy?: string | null;
};
/** What a trial of a proxy found. */
export type Checked = {
  error: string | null;
  /** The address the proxy leaves from, and its country. */
  exit: Exit | null;
  reachable: boolean;
  /** The HTTP status WhatsApp Web answered with. */
  status: number | null;
  /** The proxy that was tried, without its name and password. Nothing for a direct connection. */
  through: string | null;
  took_ms: number;
};
export type Checked2 = {
  business_name: string | null;
  id: string;
  is_business: boolean;
  lid: string | null;
  on_whatsapp: boolean;
  phone: string | null;
  username: string | null;
  /** How far WhatsApp vouches for the name of a business: `high` or `low`. Nothing when it does not say. */
  verified_level?: string | null;
};
/** How the answers to pick from look in the chat. */
export type Choices = "list" | "poll" | "numbers" | "buttons";
/** The official account of a device, without its secrets. */
export type CloudAccount = {
  account_id: string;
  catalog_id: string | null;
  /** The number as Meta describes it now. Missing when Meta did not answer. */
  number?: CloudNumber | null;
  phone_number_id: string;
  /** The address in place of Meta's own, when `cloud.connect` got one. */
  server?: string | null;
  since: number;
  /** What still has to be done, in a sentence. Missing when all is well. */
  todo?: string | null;
  /** Meta asks for this word when you enter the address of the webhook in its dashboard. */
  verify_token: string;
  version: string;
  /** Where Meta has to send its webhooks. Without `gateway` it is only the path. */
  webhook: string;
};
/** A form of several screens (a WhatsApp Flow) at Meta. */
export type CloudFlow = {
  categories: Array<string>;
  /** Where phones ask for the next screen. */
  endpoint_uri?: string | null;
  id: string;
  name: string | null;
  /** Shows the flow in a browser, for 30 days. */
  preview?: unknown;
  /** `DRAFT`, `PUBLISHED`, `DEPRECATED`, `BLOCKED` or `THROTTLED`. */
  status: string | null;
  /** What is wrong with its screens, as Meta says it. */
  validation_errors: Array<unknown>;
};
/** One page of what Meta has. `after` opens the next one. */
export type CloudFlowPage = {
  /** Send this as `after` to get the next page. Missing on the last one. */
  after?: string | null;
  items: Array<CloudFlow>;
};
/** What Meta gives back after something was made there. */
export type CloudMade = {
  category?: string | null;
  id: string;
  status?: string | null;
  validation_errors?: Array<unknown>;
};
/** A file that Meta keeps for 30 days. */
export type CloudMedia = {
  file_size?: unknown;
  id: string;
  mime_type?: string | null;
  sha256?: string | null;
};
/** A phone number at Meta. */
export type CloudNumber = {
  code_verification_status: string | null;
  display_phone_number: string | null;
  id: string;
  /** How many people a day this number may write to first, such as `TIER_1K`. */
  messaging_limit_tier: string | null;
  name_status: string | null;
  /** `CLOUD_API` once the number is registered. */
  platform_type: string | null;
  /** `GREEN`, `YELLOW`, `RED` or `UNKNOWN`: what people think of the messages. */
  quality_rating: string | null;
  /** Such as `CONNECTED`, `PENDING` or `BANNED`. */
  status: string | null;
  throughput: unknown;
  /** The name that people see. */
  verified_name: string | null;
};
/** One page of what Meta has. `after` opens the next one. */
export type CloudNumberPage = {
  /** Send this as `after` to get the next page. Missing on the last one. */
  after?: string | null;
  items: Array<CloudNumber>;
};
/** A QR code and a link that open a chat with a text already written. */
export type CloudQrCode = {
  code: string;
  deep_link_url: string | null;
  prefilled_message: string | null;
  /** The picture of the QR code. */
  qr_image_url?: string | null;
};
/** One page of what Meta has. `after` opens the next one. */
export type CloudQrCodePage = {
  /** Send this as `after` to get the next page. Missing on the last one. */
  after?: string | null;
  items: Array<CloudQrCode>;
};
/** The shop of the number. */
export type CloudShop = {
  id: string | null;
  /** People can put products into a cart. */
  is_cart_enabled: boolean | null;
  /** People see the catalog on the profile. */
  is_catalog_visible: boolean | null;
};
/** A template at Meta. */
export type CloudTemplate = {
  /** `MARKETING`, `UTILITY` or `AUTHENTICATION`. */
  category: string | null;
  /** Its parts, in Meta's own form. */
  components: Array<unknown>;
  id: string;
  language: string | null;
  name: string;
  quality_score?: unknown;
  /** Why Meta did not approve it. */
  rejected_reason?: string | null;
  /** `APPROVED`, `PENDING`, `REJECTED`, `PAUSED` or `DISABLED`. */
  status: string | null;
};
/** One page of what Meta has. `after` opens the next one. */
export type CloudTemplatePage = {
  /** Send this as `after` to get the next page. Missing on the last one. */
  after?: string | null;
  items: Array<CloudTemplate>;
};
/** The token that a customer's sign-up gives you. */
export type CloudToken = {
  /** Send it with `cloud.connect`. Nothing shows it again. */
  token: string;
};
/** It has no `Debug`, so the token and the secret cannot end up in a log. */
export type CloudWish = {
  /** The id of the WhatsApp Business account that the number belongs to. */
  account_id: string;
  /** The secret of your app at Meta. It proves that a webhook really comes from Meta. */
  app_secret: string;
  /** The id of the catalog whose products this number shows. */
  catalog_id?: string | null;
  /** Where Meta reaches this gateway, such as `https://whatsapp.example.com`. With it, WavePost points the webhook of the number here by itself, and you change nothing in Meta's dashboard. */
  gateway?: string | null;
  /** Meta's id of the phone number, a long number that is not the phone number itself. */
  phone_number_id: string;
  /** Another address for Meta's API, for a proxy of your own or for tests. */
  server?: string | null;
  /** The access token of a system user, with the rights `whatsapp_business_messaging` and `whatsapp_business_management`. Nothing shows it again. */
  token: string;
  /** The version of Meta's API, such as `v27.0`. The newest one that this WavePost knows when left out. */
  version?: string | null;
};
export type CodeBy = "sms" | "voice";
export type CodeChecked = {
  /** True once. The same code never works a second time. */
  ok: boolean;
  /** `wrong`, `expired`, `too_many_tries` or `no_code`, when it is not right. */
  reason?: string | null;
  /** How often the person can still try this code. */
  tries_left: number;
};
export type CodeSent = {
  /** When this person can get another code. */
  again_at: number;
  expires_at: number;
  message_id: string;
  to: string;
};
/** A template at Meta for login codes. */
export type CodeTemplate = {
  /** The language of the template as Meta writes it, such as `en` or `pt_BR`. */
  language: string;
  name: string;
};
export type Collection = {
  id: string | null;
  /** There may be more products than `products_limit` let through. */
  more: boolean;
  name: string | null;
  products: Array<Product>;
};
export type CollectionState = {
  id: string;
  /** What WhatsApp decided about it: `approved`, `pending` or `rejected`. */
  review: string | null;
};
export type Collections = {
  collections: Array<Collection>;
  next: string | null;
};
/** Create a community. */
export type CommunityCreate = {
  /** People need approval before they join. */
  approve_members?: boolean;
  /** What the community is about. */
  description?: string | null;
  /** Members may add groups without being admin. */
  members_can_add_groups?: boolean;
  /** The name of the community. */
  name: string;
};
export type Condition = {
  facts: Array<Fact>;
  next: string | null;
  /** The worst of the facts. */
  state: Mood;
  summary: string;
};
/** How a number is connected to an inbox of Chatwoot. */
export type Connection = {
  /** The number in the address of Chatwoot, after `/accounts/`. */
  account_id: number;
  /** Also show what your programs send over the API. Each person they write to gets a conversation. */
  api_messages: boolean;
  created_at: number | null;
  device: string;
  /** It comes from the environment of the gateway, and is changed there. */
  from_environment: boolean;
  /** Where Chatwoot reaches this gateway, such as `https://whatsapp.example.com`. */
  gateway: string | null;
  has_secret: boolean;
  has_token: boolean;
  /** The inbox to use. Left out, one is made. */
  inbox_id: number | null;
  /** The name of an inbox that is made. */
  inbox_name: string | null;
  /** Leave a message on WhatsApp when an agent deletes it in Chatwoot. */
  keep_deleted: boolean;
  /** Leave a chat unread on WhatsApp when an agent answers it. */
  keep_unread: boolean;
  /** The language of what the gateway itself writes to the agents: `en`, `id`, `pt` or `es`. */
  language: Language;
  /** How the newest message to Chatwoot went. */
  last?: Last | null;
  /** When the number is no longer linked, tell the agent who answers a link that links it again. Whoever reads that conversation in Chatwoot can use it, once. The browser of an agent has to reach `gateway` for it. */
  link_page: boolean;
  /** Start a new conversation when the last one is resolved. Otherwise that one opens again. */
  new_conversation: boolean;
  /** Send links without a preview. */
  no_previews: boolean;
  paused: boolean;
  /** New conversations wait as pending, for a bot to look at them first. */
  pending: boolean;
  /** Show what is written on the phone as a private note, and not as an answer. */
  phone_as_note: boolean;
  /** Proves that a request comes from Chatwoot. Taken from the inbox when you leave it out. Never shown again. */
  secret: string | null;
  /** Write the name of the agent above each answer. */
  sign: boolean;
  /** Chats that stay out of Chatwoot. */
  skip_chats: Array<Address>;
  skip_groups: boolean;
  /** Point the inbox here, also when it sends its messages to another address now. */
  take_over: boolean;
  /** The access token of an administrator, from the profile settings of Chatwoot. Never shown again. */
  token: string | null;
  updated_at: number | null;
  /** Where Chatwoot is, such as `https://chat.example.com`. */
  url: string;
  /** Where the inbox sends the answers of the agents. */
  webhook_url: string | null;
};
export type Contact = {
  /** This number blocked the person. */
  blocked: boolean;
  /** A favourite in the app on the phone. */
  favorite: boolean;
  /** Your own fields, such as a customer number. WhatsApp never sees them. */
  fields?: Record<string, unknown>;
  id: string;
  /** The labels of WhatsApp Business on the chat with this person. */
  labels?: Array<OnChat>;
  /** WhatsApp's hidden id of this person. */
  lid: string | null;
  /** The best name known: from the address book, or else the one the person chose. */
  name: string | null;
  /** Your own note. WhatsApp never sees it. */
  note: string | null;
  /** The name the person chose. */
  own_name: string | null;
  /** The note somebody wrote in the WhatsApp Business app. */
  phone_note?: string | null;
  /** In the address book of the phone. */
  saved: boolean;
  /** From the address book of the phone. */
  saved_name: string | null;
  username: string | null;
};
export type ContactCard = {
  email?: string | null;
  name: string;
  organization?: string | null;
  /** Phone number with country code. The person can then be opened in WhatsApp with one tap. */
  phone?: string | null;
  url?: string | null;
  /** A complete vCard. It replaces the other fields. */
  vcard?: string | null;
};
/** Check which numbers are on WhatsApp. */
export type ContactCheck = {
  /** At most 500 at a time. */
  phones: Array<Address>;
};
export type Contacts = {
  contacts: Array<Contact>;
  total: number;
};
export type Content = {
  /** Show a preview of the first link in the text. */
  link_preview?: boolean;
  text: string;
  type: "text";
} | {
  description?: string | null;
  picture?: Media | null;
  /** Text above the link. */
  text?: string | null;
  title?: string | null;
  type: "link";
  url: string;
} | {
  caption?: string | null;
  /** Shrink it to 1600 pixels first, like the phone app does. */
  compress?: boolean;
  file: Media;
  type: "image";
  view_once?: boolean;
} | {
  caption?: string | null;
  /** Shrink it to 1280 pixels first, like the phone app does. */
  compress?: boolean;
  file: Media;
  type: "video";
  view_once?: boolean;
} | {
  caption?: string | null;
  file: Media;
  type: "gif";
} | {
  file: Media;
  type: "video_note";
} | {
  file: Media;
  type: "voice";
  view_once?: boolean;
} | {
  file: Media;
  type: "audio";
} | {
  caption?: string | null;
  file: Media;
  type: "document";
} | {
  file: Media;
  type: "sticker";
} | {
  address?: string | null;
  latitude: number;
  longitude: number;
  name?: string | null;
  /** Shown on the message in place of the map. */
  picture?: Media | null;
  type: "location";
  url?: string | null;
} | {
  accuracy_meters?: number | null;
  caption?: string | null;
  /** Direction in degrees from north. */
  heading?: number | null;
  latitude: number;
  longitude: number;
  /** Shown on the message in place of the map. */
  picture?: Media | null;
  /** Counts up with every update of the same live location. */
  sequence?: number;
  /** Meters per second. */
  speed?: number | null;
  type: "live_location";
} | {
  contacts: Array<ContactCard>;
  type: "contacts";
} | {
  /** How many answers one person may pick. One when left out. */
  choices?: number;
  /** When the voting ends, in seconds since 1970. A vote after it does not count. */
  ends_at?: number | null;
  /** The people in the chat do not see who voted for what. You still do. */
  hidden_voters?: boolean;
  /** 2 to 12 answers. */
  options: Array<string>;
  question: string;
  type: "poll";
} | {
  /** The right answer, written exactly like in `options`. */
  correct: string;
  options: Array<string>;
  question: string;
  type: "quiz";
} | {
  /** Set when it was called off, which `messages.call_off` does. */
  canceled?: boolean;
  description?: string | null;
  ends_at?: number | null;
  /** Let people bring guests. */
  extra_guests?: boolean;
  join_link?: string | null;
  name: string;
  place?: Place | null;
  /** Unix time in seconds. */
  starts_at: number;
  type: "event";
} | {
  /** The text on the button that opens the list. */
  button: string;
  footer?: string | null;
  sections: Array<ListSection>;
  text: string;
  title?: string | null;
  type: "list";
} | {
  buttons: Array<Button>;
  file?: Media | null;
  footer?: string | null;
  text: string;
  title?: string | null;
  type: "buttons";
} | {
  /** 2 to 10 cards. */
  cards: Array<Card>;
  footer?: string | null;
  text: string;
  type: "carousel";
} | {
  /** Three letters, such as `USD`. */
  currency?: string | null;
  description?: string | null;
  file?: Media | null;
  footer?: string | null;
  /** The business that owns the catalog. */
  owner: Address;
  price?: number | null;
  product_id: string;
  /** Lower than the price, which is then shown crossed out. */
  sale_price?: number | null;
  text?: string | null;
  title: string;
  type: "product";
  url?: string | null;
} | {
  /** The text on the button that opens the list. */
  button: string;
  footer?: string | null;
  /** The business that owns the catalog. */
  owner: Address;
  /** At most 30 products in all. The picture of the first one is on the message. */
  sections: Array<ProductGroup>;
  text: string;
  title?: string | null;
  type: "products";
} | {
  description?: string | null;
  file?: Media | null;
  footer?: string | null;
  /** The business that owns the catalog. */
  owner: Address;
  text?: string | null;
  title: string;
  type: "catalog";
} | {
  currency?: string | null;
  /** How many products. */
  items?: number | null;
  /** The id of the order. */
  order: string;
  /** The business that sells them. */
  seller?: string | null;
  text?: string | null;
  title?: string | null;
  /** Opens the order. WhatsApp makes it together with the id. */
  token: string;
  /** The total times 1000. */
  total_1000?: number | null;
  type: "order";
} | {
  bill: Bill;
  /** An image above it. */
  file?: Media | null;
  footer?: string | null;
  text: string;
  type: "bill";
} | {
  footer?: string | null;
  /** Why, such as the reason it was cancelled. */
  note?: string | null;
  /** The `reference` of the bill. */
  reference: string;
  status: OrderStep;
  text: string;
  type: "order_status";
} | {
  file: Media;
  note?: string | null;
  /** Your own number of the invoice. */
  token?: string | null;
  type: "invoice";
} | {
  amount: number;
  /** Three letters, such as `INR`. */
  currency: string;
  /** Unix time in seconds. */
  expires_at?: number | null;
  note?: string | null;
  type: "payment_request";
} | {
  /** Set when it was called off, which `messages.call_off` does. */
  canceled?: boolean;
  /** Unix time in seconds. */
  starts_at: number;
  title: string;
  type: "scheduled_call";
  video?: boolean;
} | {
  caption?: string | null;
  channel: Address;
  name: string;
  /** The picture on the card. */
  picture?: Media | null;
  type: "channel_invite";
} | {
  /** Such as `{"extendedTextMessage": {"text": "Hello"}}`. Bytes are base64. It goes out as it is, without mentions or an answer added. */
  message: unknown;
  type: "raw";
} | {
  caption?: string | null;
  /** The code at the end of the invite link, or the one a group operation returned for this person. */
  code: string;
  expires_at?: number | null;
  group: Address;
  name: string;
  type: "group_invite";
} | {
  caption?: string | null;
  channel: Address;
  expires_at?: number | null;
  name: string;
  type: "channel_admin_invite";
} | {
  /** 2 to 30 images or videos. */
  items: Array<AlbumItem>;
  type: "album";
} | {
  type: "phone_request";
} | {
  footer?: string | null;
  text: string;
  type: "location_request";
} | {
  /** What fills the blanks, in Meta's own form: `[{"type": "body", "parameters": [{"type": "text", "text": "Ben"}]}]`. */
  components?: Array<unknown>;
  /** The language of the template as Meta writes it, such as `id` or `en_US`. */
  language: string;
  name: string;
  type: "template";
} | {
  /** The text on the button that opens the form. */
  button: string;
  /** What the first screen gets to show. */
  data?: unknown;
  /** Send a flow that is not published yet, to try it. */
  draft?: boolean;
  /** The id of the flow, or its name. */
  flow: string;
  footer?: string | null;
  /** The first screen. Without it, the endpoint of the flow is asked. */
  screen?: string | null;
  text: string;
  title?: string | null;
  /** Your own word for this one form. It comes back with the answers. */
  token?: string | null;
  type: "flow";
} | {
  kind: string;
  text?: string | null;
  type: "other";
} | {
  reason: string;
  type: "unreadable";
} | {
  description?: string | null;
  /** Where it was picked: `list`, `buttons`, `template` or `interactive`. */
  from?: string;
  id: string;
  text: string;
  type: "choice";
};
export type ContentAnswer = {
  /** Show a preview of the first link in the text. */
  link_preview: boolean;
  text: string;
  type: "text";
} | {
  description: string | null;
  picture: MediaAnswer | null;
  /** Text above the link. */
  text: string | null;
  title: string | null;
  type: "link";
  url: string;
} | {
  caption: string | null;
  /** Shrink it to 1600 pixels first, like the phone app does. */
  compress: boolean;
  file: MediaAnswer;
  type: "image";
  view_once: boolean;
} | {
  caption: string | null;
  /** Shrink it to 1280 pixels first, like the phone app does. */
  compress: boolean;
  file: MediaAnswer;
  type: "video";
  view_once: boolean;
} | {
  caption: string | null;
  file: MediaAnswer;
  type: "gif";
} | {
  file: MediaAnswer;
  type: "video_note";
} | {
  file: MediaAnswer;
  type: "voice";
  view_once: boolean;
} | {
  file: MediaAnswer;
  type: "audio";
} | {
  caption: string | null;
  file: MediaAnswer;
  type: "document";
} | {
  file: MediaAnswer;
  type: "sticker";
} | {
  address: string | null;
  latitude: number;
  longitude: number;
  name: string | null;
  /** Shown on the message in place of the map. */
  picture?: MediaAnswer | null;
  type: "location";
  url: string | null;
} | {
  accuracy_meters: number | null;
  caption: string | null;
  /** Direction in degrees from north. */
  heading: number | null;
  latitude: number;
  longitude: number;
  /** Shown on the message in place of the map. */
  picture?: MediaAnswer | null;
  /** Counts up with every update of the same live location. */
  sequence: number;
  /** Meters per second. */
  speed: number | null;
  type: "live_location";
} | {
  contacts: Array<ContactCard>;
  type: "contacts";
} | {
  /** How many answers one person may pick. One when left out. */
  choices: number;
  /** When the voting ends, in seconds since 1970. A vote after it does not count. */
  ends_at?: number | null;
  /** The people in the chat do not see who voted for what. You still do. */
  hidden_voters?: boolean;
  /** 2 to 12 answers. */
  options: Array<string>;
  question: string;
  type: "poll";
} | {
  /** The right answer, written exactly like in `options`. */
  correct: string;
  options: Array<string>;
  question: string;
  type: "quiz";
} | {
  /** Set when it was called off, which `messages.call_off` does. */
  canceled?: boolean;
  description: string | null;
  ends_at: number | null;
  /** Let people bring guests. */
  extra_guests: boolean;
  join_link: string | null;
  name: string;
  place: Place | null;
  /** Unix time in seconds. */
  starts_at: number;
  type: "event";
} | {
  /** The text on the button that opens the list. */
  button: string;
  footer: string | null;
  sections: Array<ListSectionAnswer>;
  text: string;
  title: string | null;
  type: "list";
} | {
  buttons: Array<Button>;
  file: MediaAnswer | null;
  footer: string | null;
  text: string;
  title: string | null;
  type: "buttons";
} | {
  /** 2 to 10 cards. */
  cards: Array<CardAnswer>;
  footer: string | null;
  text: string;
  type: "carousel";
} | {
  /** Three letters, such as `USD`. */
  currency: string | null;
  description: string | null;
  file: MediaAnswer | null;
  footer: string | null;
  /** The business that owns the catalog. */
  owner: Address;
  price: number | null;
  product_id: string;
  /** Lower than the price, which is then shown crossed out. */
  sale_price?: number | null;
  text: string | null;
  title: string;
  type: "product";
  url: string | null;
} | {
  /** The text on the button that opens the list. */
  button: string;
  footer: string | null;
  /** The business that owns the catalog. */
  owner: Address;
  /** At most 30 products in all. The picture of the first one is on the message. */
  sections: Array<ProductGroupAnswer>;
  text: string;
  title: string | null;
  type: "products";
} | {
  description: string | null;
  file: MediaAnswer | null;
  footer: string | null;
  /** The business that owns the catalog. */
  owner: Address;
  text: string | null;
  title: string;
  type: "catalog";
} | {
  currency: string | null;
  /** How many products. */
  items: number | null;
  /** The id of the order. */
  order: string;
  /** The business that sells them. */
  seller: string | null;
  text: string | null;
  title: string | null;
  /** Opens the order. WhatsApp makes it together with the id. */
  token: string;
  /** The total times 1000. */
  total_1000: number | null;
  type: "order";
} | {
  bill: BillAnswer;
  /** An image above it. */
  file: MediaAnswer | null;
  footer: string | null;
  text: string;
  type: "bill";
} | {
  footer: string | null;
  /** Why, such as the reason it was cancelled. */
  note: string | null;
  /** The `reference` of the bill. */
  reference: string;
  status: OrderStep;
  text: string;
  type: "order_status";
} | {
  file: MediaAnswer;
  note: string | null;
  /** Your own number of the invoice. */
  token: string | null;
  type: "invoice";
} | {
  amount: number;
  /** Three letters, such as `INR`. */
  currency: string;
  /** Unix time in seconds. */
  expires_at: number | null;
  note: string | null;
  type: "payment_request";
} | {
  /** Set when it was called off, which `messages.call_off` does. */
  canceled?: boolean;
  /** Unix time in seconds. */
  starts_at: number;
  title: string;
  type: "scheduled_call";
  video: boolean;
} | {
  caption: string | null;
  channel: Address;
  name: string;
  /** The picture on the card. */
  picture: MediaAnswer | null;
  type: "channel_invite";
} | {
  /** Such as `{"extendedTextMessage": {"text": "Hello"}}`. Bytes are base64. It goes out as it is, without mentions or an answer added. */
  message: unknown;
  type: "raw";
} | {
  caption: string | null;
  /** The code at the end of the invite link, or the one a group operation returned for this person. */
  code: string;
  expires_at: number | null;
  group: Address;
  name: string;
  type: "group_invite";
} | {
  caption: string | null;
  channel: Address;
  expires_at: number | null;
  name: string;
  type: "channel_admin_invite";
} | {
  /** 2 to 30 images or videos. */
  items: Array<AlbumItemAnswer>;
  type: "album";
} | {
  type: "phone_request";
} | {
  footer: string | null;
  text: string;
  type: "location_request";
} | {
  /** What fills the blanks, in Meta's own form: `[{"type": "body", "parameters": [{"type": "text", "text": "Ben"}]}]`. */
  components: Array<unknown>;
  /** The language of the template as Meta writes it, such as `id` or `en_US`. */
  language: string;
  name: string;
  type: "template";
} | {
  /** The text on the button that opens the form. */
  button: string;
  /** What the first screen gets to show. */
  data: unknown;
  /** Send a flow that is not published yet, to try it. */
  draft: boolean;
  /** The id of the flow, or its name. */
  flow: string;
  footer: string | null;
  /** The first screen. Without it, the endpoint of the flow is asked. */
  screen: string | null;
  text: string;
  title: string | null;
  /** Your own word for this one form. It comes back with the answers. */
  token: string | null;
  type: "flow";
} | {
  kind: string;
  text: string | null;
  type: "other";
} | {
  reason: string;
  type: "unreadable";
} | {
  description: string | null;
  /** Where it was picked: `list`, `buttons`, `template` or `interactive`. */
  from: string;
  id: string;
  text: string;
  type: "choice";
};
export type Convert = {
  file: Media;
  to: Fit;
};
export type CopyFlows = {
  /** The account that has them now. */
  from_account: string;
  /** The names of the flows. All of them when left out. */
  names?: Array<string>;
};
export type Count = {
  count: number;
  name: string;
};
/** A country, with the two letters that `channels.directory` takes. */
export type Country = {
  code: string;
  name: string;
};
export type Counts = {
  cancelled: number;
  delivered: number;
  failed: number;
  pending: number;
  read: number;
  /** Given to WhatsApp, no answer yet. */
  sending: number;
  /** Accepted by WhatsApp, also counting the delivered and read ones. */
  sent: number;
  /** Left out: opted out, or not on WhatsApp. */
  skipped: number;
  total: number;
};
export type CreateDevice = {
  /** Your own name for it, such as `shop`. One is made up when you leave it out. */
  id?: string | null;
  /** Go to WhatsApp through this proxy, such as `socks5://user:password@host:1080`. */
  proxy?: string | null;
  /** Where to send the events of this device. More webhooks can be added later. */
  webhook?: Wish | null;
};
export type CreateKey = {
  /** The only addresses it works from, such as `203.0.113.7` or `10.0.0.0/8`. All when left out. */
  addresses?: Array<string>;
  /** The only devices this key may use. All devices when left out. */
  devices?: Array<string>;
  /** Unix time in seconds. The key never expires when left out. */
  expires_at?: number | null;
  /** For a script or an AI agent: whom it may write to, how much, when, and whether a person approves each message. */
  limits?: Limits | null;
  /** What the key is for, so that you know it again. */
  name: string;
  /** What the key may do. Give each key only what it needs. */
  permissions: Array<Scope>;
  /** So many requests a minute at most. The next one gets 429 and how long to wait. No limit when left out. */
  requests_per_minute?: number | null;
};
export type Current = {
  /** Nothing when this device was in no call since the gateway started. */
  call: LiveCall | null;
};
export type Delivery = {
  attempts: number;
  body: unknown;
  created_at: number;
  device: string;
  error: string | null;
  event: string;
  id: number;
  /** The person or group it is about, when their name is known. */
  name?: string | null;
  /** Nothing also while it waits for a webhook that pauses by itself. */
  next_at: number | null;
  /** Sent along as `X-Webhook-Request-Id`, the same for every attempt. */
  request_id: string;
  /** `delivered`, `waiting` or `failed`. */
  state: string;
  /** The status code of the last answer. */
  status: number | null;
  took_ms: number | null;
  /** The newest 20 tries, newest first. Only there when you ask for this delivery alone. */
  tries?: Array<Try> | null;
  /** Where it was sent, without a password and without what follows a question mark. */
  url: string;
  webhook: string;
};
/** Who gets a message: a phone number with country code, a username such as `@demo`, or the address of a group or channel. */
export type Destination = string;
export type Device = {
  /** What people read below the name of this number. */
  about?: string | null;
  /** How its messages travel: `phone` for a linked phone, `cloud` for Meta's official API, `relay` for a program of yours. */
  connection: string;
  created_at: number;
  id: string;
  /** The number uses WhatsApp Business. */
  is_business: boolean;
  jid: string | null;
  /** WhatsApp's hidden id of this number. Others may mention it by this one. */
  lid: string | null;
  /** When its link with the phone ended, for a number that had one. */
  logged_out_at?: number | null;
  name: string | null;
  /** The address of its picture. It works for some days. */
  picture_url?: string | null;
  restricted_reason: string | null;
  restricted_until: number | null;
  /** `logged_in` when it works, `connecting` while a QR code waits, `stopped` when somebody stopped it, otherwise `disconnected`. */
  state: string;
  /** Your own tags for it, from `devices.change_settings`. */
  tags?: Array<string>;
  waiting: number;
};
/** The counters start at zero with the server. */
export type DeviceMetrics = {
  failed: number;
  id: string;
  linked: boolean;
  online: boolean;
  received: number;
  /** Whether WhatsApp keeps this number from starting new chats. */
  restricted: boolean;
  sent: number;
  /** Disconnected on purpose, until somebody connects it again. */
  stopped: boolean;
  /** Messages that came without their words. */
  unreadable: number;
  /** Messages in the queue. */
  waiting: number;
};
/** Fetch the chats, contacts, labels and settings of the phone again, when they went out of step. */
export type DeviceResync = {
  /** Only the changes since the last time, instead of everything. */
  only_new?: boolean;
};
/** How one device behaves. Send only the fields that change. */
export type DeviceSettings = {
  /** Let another number take over this device with its chats and history. Without it, WavePost unlinks the other number again, so the chats of two numbers never mix. */
  allow_other_number: boolean;
  /** For a number on the official API: the template at Meta that carries its login codes. Meta takes codes in no other message. It is of the category `AUTHENTICATION`, with a button that copies the code. */
  code_template: CodeTemplate | null;
  /** Fetch each file that arrives at once, when it has at most so many megabytes. 0 leaves it with WhatsApp until somebody opens it, and WhatsApp removes old files. */
  fetch_files_mb: number;
  /** Your own notes about this device, such as `{"branch": "Lisbon", "customer": 4711}`. WhatsApp never sees them. */
  fields: Record<string, unknown>;
  /** How many days of earlier messages the phone hands over when the number is linked, up to 1095. 0 takes none, and left out WhatsApp chooses. It counts the next time the number is linked. */
  history_days: number | null;
  /** How many megabytes of earlier messages the phone may hand over at most when the number is linked, up to 102400. Left out, WhatsApp chooses. It counts the next time the number is linked. */
  history_mb: number | null;
  /** The picture beside that name. It counts the next time the number is linked. With `history_days` above 90 it is always the one of Windows. */
  icon_on_phone: Icon;
  ignore_channels: boolean;
  /** Do not store messages of groups, and send no webhooks for them. */
  ignore_groups: boolean;
  ignore_statuses: boolean;
  /** For `important_via` on the official API: a template at Meta with one blank, which takes the whole text. Meta wants one for people who did not write to that number in the last 24 hours. */
  important_template: ImportantTemplate | null;
  /** The device that carries the messages marked `important` while WhatsApp restricts this number or its phone is logged out: one on the official API, or one that hands its messages to your program, for SMS for example. */
  important_via: string | null;
  /** Keep the words and the file of a message that its writer deletes for everyone. `deleted_at` says that it was deleted. */
  keep_deleted: boolean;
  /** Keep only so many of the newest messages in each chat. Older ones are removed once an hour. Without a number the settings of the server decide. */
  keep_per_chat: number | null;
  /** Show a preview of the first link in every text this number sends, also when the request does not ask for one. */
  link_previews: boolean;
  /** Send read receipts for every message that arrives. */
  mark_read: boolean;
  /** The name your phone shows for WavePost under Linked devices. It counts the next time the number is linked. */
  name_on_phone: string | null;
  /** New chats this device may start per day. When left out it grows with the age of the link: 20 on the first day, no limit after a month. 0 means no limit. */
  new_chats_per_day: number | null;
  /** New chats this device may start per minute. The server's setting counts when left out. 0 means no limit. */
  new_chats_per_minute: number | null;
  /** This number only sends. What people write to it stays on the phone: it is not stored here, not told to your programs and sets off no rule. Receipts still come, and the words that end the blasts still work. */
  only_send: boolean;
  /** Whoever sends exactly one of these words gets blasts again. */
  opt_in_words: Array<string>;
  /** Sent once to a person who opts out. */
  opt_out_reply: string | null;
  /** Whoever sends exactly one of these words gets no more blasts. */
  opt_out_words: Array<string>;
  /** Mark a chat as read when this number writes in it, the way a phone does. People see then that you read them. */
  read_on_answer: boolean;
  /** How many times in a row WavePost opens a lost connection anew before it leaves the device stopped. 0 stops it at the first cut. Without a number it never gives up. */
  reconnect_tries: number | null;
  /** Files that are never fetched from WhatsApp, by ending or by type, such as `exe`, `apk` or `application/zip`. */
  refused_files: Array<string>;
  /** Sent to the caller after a declined call. */
  reject_call_reply: string | null;
  /** Decline every incoming call. */
  reject_calls: boolean;
  /** Every so many hours the number sends a message to itself, which deletes itself again. When WhatsApp does not answer it, the connection is opened anew. 0 means never. */
  self_test_hours: number;
  /** The hours in which this number writes to people who did not write in the last 24 hours. Outside of them such a message waits for the next opening. Answers go out at any time, and so does a message with `any_hour`. */
  send_hours: HoursAnswer | null;
  /** Show this number as online all the time. Its phone stays silent for new messages then. */
  show_online: boolean;
  /** Your own tags, to find and group your devices by, such as `north` or `test`. */
  tags: Array<string>;
  /** Seconds a number may be away before `device.disconnected` tells your programs. A cut that ends sooner stays quiet. 0 tells every cut at once. */
  tell_offline_after: number;
};
export type DifyApp = "workflow" | "completion" | "chat";
export type Directory = {
  channels: Array<Channel>;
  /** Pass it as `after` to read on. Nothing on the last page. */
  next: string | null;
};
/** The answer of operations that have nothing to tell besides success. */
export type Done = {
  ok: boolean;
};
/** Everything stored about one person. */
export type Dossier = {
  calls: Array<Call>;
  contact: Contact | null;
  /** Newest first: the chat with this person, and what they wrote in groups. */
  messages: Array<Message>;
  /** Give it as `before` for the messages that come next. Missing at the end. */
  next?: number | null;
  /** They asked for no more bulk messages. */
  opted_out: boolean;
  reactions: Array<Mark>;
  votes: Array<Mark>;
};
export type Ended = {
  /** How many people get no more of it. */
  ended: number;
};
export type Entry = {
  /** What it was done to: the id of a message, a group, a webhook and so on. */
  about: string | null;
  /** The address it came from. */
  address: string | null;
  /** Unix seconds. */
  at: number;
  device: string | null;
  /** The code of the error. Nothing when it went well. */
  error: string | null;
  /** The API key. Nothing for the login of the owner. */
  key: string | null;
  /** Such as `messages.send`. */
  operation: string;
  /** The name of the key at that time, or `owner`. */
  who: string;
};
export type Erased = {
  calls: number;
  /** Events, and deliveries to webhooks, that named this person. */
  events: number;
  files: number;
  messages: number;
  reactions: number;
  votes: number;
};
/** Where a proxy leaves to the internet. */
export type Exit = {
  address: string;
  /** Two letters, such as `ID`. */
  country: string | null;
};
export type ExportDevice = {
  /** Seals the file, with 12 characters or more. The file holds the keys of the number, so nobody may open it without this. */
  password: string;
  /** Take the files of its messages along. */
  with_files?: boolean;
};
/** What every kind of message can carry besides its content. */
export type Extras = {
  /** The album this picture belongs to, and its place in it. */
  album?: [string, number];
  /** It goes out at once, also outside the sending hours of the device. */
  any_hour?: boolean;
  /** Who can see a status update. */
  audience?: Array<Address>;
  /** A person wrote it, so the bots leave the chat to them. */
  by_person?: boolean;
  /** The login code in its text. On the official API it goes out in a template for codes. */
  code?: string | null;
  disappearing_seconds?: number | null;
  forwarded?: boolean;
  /** The post of a channel that a forwarded message came from. */
  from_channel?: FromChannel | null;
  /** It goes into the status of the group, not into its chat. */
  group_status?: boolean;
  /** It goes through the device in `important_via` while this number is restricted or logged out. */
  important?: boolean;
  mention_all?: boolean;
  mentions?: Array<Address>;
  /** Where a received message came from. */
  origin?: Origin | null;
  /** Let the people who see a status update share it further. */
  reshare?: boolean;
  /** Decrypts the votes of a poll and the answers to an event. */
  secret?: string | null;
  style?: Style | null;
  /** Show "typing" for this many seconds before it goes out. */
  typing_seconds?: number | null;
  /** The device that carried it instead of this one. */
  via?: string | null;
};
export type Fact = {
  /** Of a number: `connection`, `restriction`, `queue`, `messages`, `new_chats`, `whatsapp_limit`, `answers`, `self_test` or `webhooks`. Of the server: `disk`, `bucket`, `postgres`, `memory`, `numbers`, `faults`, `version`, `update`, `certificate`, `messages` or `webhooks`. */
  about: string;
  /** The moment the text speaks of: since when, or until when for a restriction. */
  at: number | null;
  /** What to do about it. Nothing when it is fine. */
  next: string | null;
  state: Mood;
  text: string;
};
export type Facts = {
  animated?: boolean;
  height?: number | null;
  /** How many pages a document has. */
  pages?: number | null;
  seconds?: number | null;
  /** SHA-256 of a received file, in base64. */
  sha256?: string | null;
  size: number;
  /** A small JPEG in base64. */
  thumbnail?: string | null;
  /** 64 steps of loudness in base64. */
  waveform?: string | null;
  width?: number | null;
};
/** An update that was tried here and did not come up. */
export type Failed = {
  /** When the version before took over again. */
  at: number;
  version: string;
};
export type FileLink = {
  until: number;
  /** Put it behind the address of your gateway. Whoever has it can read this one file, and nothing else. */
  url: string;
};
/** What a file is made fit for. */
export type Fit = "image" | "video" | "audio" | "sticker" | "gif" | "video_note" | "voice";
/** The data endpoint for the flows of a device. */
export type FlowEndpoint = {
  /** Enter this as `endpoint_uri` of a flow. Without `gateway` in cloud.connect it is only the path. */
  address: string;
  /** `VALID` when Meta has this key and trusts it. `MISMATCH` when the number was registered again: set the endpoint once more. */
  at_meta: string | null;
  forward_url: string | null;
  /** The key that Meta seals with. */
  public_key: string | null;
  /** Your address can check the header `X-Hub-Signature-256` with this word, like that of a webhook. */
  secret: string | null;
};
export type FlowEndpointWish = {
  /** Your address that says which screen comes next. It gets what the person filled in as JSON, and answers with `{"screen": "...", "data": {...}}`. Without it, this only answers Meta's checks. */
  forward_url?: string | null;
  /** Your own RSA key of 2048 bits or more, as `openssl genpkey` writes it. One is made here when left out, and then it never leaves this server. */
  private_key?: string | null;
};
/** A few messages that go to a person one after the other, until the person answers. */
export type FollowUp = {
  counts: FollowUpCounts;
  created_at: number;
  id: string;
  name: string;
  /** 1 to 20 messages, in their order. */
  steps: Array<FollowUpStepAnswer>;
  updated_at: number;
};
/** How many people stand where. */
export type FollowUpCounts = {
  answered: number;
  /** WhatsApp accepted every message and the person has not answered. */
  completed: number;
  failed: number;
  /** Ended by you, or because the person wants no such messages. */
  stopped: number;
  total: number;
  /** More messages will go to them. */
  waiting: number;
};
/** Where one person stands in a follow-up. */
export type FollowUpPerson = {
  chat: string;
  ended_at: number | null;
  error: string | null;
  message_id: string | null;
  /** For the next page: `before`. */
  n: number;
  /** Their name, when it is known. */
  name?: string | null;
  next_at: number | null;
  /** Messages WhatsApp accepted. */
  sent: number;
  started_at: number;
  /** `waiting`, `answered`, `completed`, `stopped`, `opted_out` or `failed`. */
  status: string;
};
export type FollowUpStarted = {
  /** Were in the middle of it already. Nothing changed for them. */
  already: number;
  /** Why it could not start for somebody, at most 100 of them. */
  errors: Array<RowError>;
  opted_out: number;
  started: number;
};
export type FollowUpStep = {
  /** Seconds after the message before it, or after the start. 86400 is a day. */
  after_seconds: number;
  /** What to send. `{{name}}` becomes the value of the person. */
  content: Content;
};
export type FollowUpStepAnswer = {
  /** Seconds after the message before it, or after the start. 86400 is a day. */
  after_seconds: number;
  /** What to send. `{{name}}` becomes the value of the person. */
  content: ContentAnswer;
};
export type Follower = {
  id: string;
  name: string | null;
  role: string | null;
};
export type Font = "system" | "bold" | "script" | "handwritten" | "serif" | "heavy" | "typewriter";
/** The form of the events of a webhook. */
export type Form = "wavepost" | "evolution_api" | "waha" | "openwa" | "wuzapi" | "wuzapi_json" | "google_sheets";
export type Found = {
  messages: Array<Message>;
  /** The names that are known of the chats and senders in this answer. */
  names: Record<string, string>;
  next_before: number | null;
  /** Only when you asked to count. */
  total: number | null;
};
export type Found2 = {
  found: boolean;
  id: string | null;
  is_business: boolean;
  /** This username is protected: ask its owner for the key and send it as `key`. */
  needs_key: boolean;
  phone: string | null;
};
export type FromChannel = {
  channel: string;
  name: string;
  server_id: number;
};
export type GraphVerb = "GET" | "POST" | "DELETE";
export type Group = {
  /** Whether this number may write in the group. */
  can_write?: boolean | null;
  /** The community this group belongs to. */
  community: string | null;
  created_at: number | null;
  /** The country of the phone number that made the group. */
  creator_country?: string | null;
  described_at?: number | null;
  description: string | null;
  /** People are named by WhatsApp's hidden ids instead of phone numbers. */
  hides_numbers?: boolean;
  id: string;
  /** You asked for the details, and WhatsApp did not give them for this group. */
  incomplete?: boolean;
  /** The announcement group of its community. */
  is_announcement_group?: boolean;
  is_community: boolean;
  name: string | null;
  /** The rest is known only when you ask for one group, or for the details of all. */
  named_at?: number | null;
  /** Only for a new group: the people who are not in it, and why. */
  not_added?: Array<Change>;
  owner: string | null;
  participant_count: number | null;
  /** Left out in lists, unless you ask for the details. */
  participants?: Array<Participant>;
  /** Only behind an invite link: the address of the picture. */
  picture_url?: string | null;
  /** What this number is in the group: `member`, `admin` or `owner`. */
  role?: string | null;
  settings: GroupState | null;
  /** Only for a new group: why a setting you asked for is not on. */
  settings_error?: string | null;
  /** WhatsApp closed this group. */
  suspended?: boolean;
};
/** Create a group. Whoever could not be added is named in `not_added`. */
export type GroupCreate = {
  /** Put the new group in this community. */
  community?: Address | null;
  /** The words under the name of the group. Empty takes them away. */
  description?: string | null;
  /** Messages disappear after this many seconds: 86400, 604800 or 7776000. */
  disappearing_seconds?: number | null;
  /** The name of the group. */
  name: string;
  /** The people to begin with. This number is in it by itself. */
  participants?: Array<Address>;
  /** The settings to begin with. */
  settings?: GroupWishes;
};
/** Join a group with an invite link. */
export type GroupJoin = {
  /** The link of the group, or the code at its end. */
  invite: string;
};
/** Join a group with a private invitation that an admin sent to this number. */
export type GroupJoinPrivate = {
  admin: Address;
  /** The code of the invitation, from the message with it. */
  code: string;
  /** When the invitation ends, from the message with it. */
  expires_at: number;
  group: Address;
};
export type GroupState = {
  approve_members: boolean;
  disappearing_seconds: number | null;
  members_can_add: boolean | null;
  members_can_share_link?: boolean | null;
  only_admins_edit: boolean;
  only_admins_send: boolean;
};
/** Who writes in a group, and who never does. */
export type GroupStats = {
  /** Messages of people who have left the group. */
  from_former: number;
  id: string;
  /** Everybody in the group now, the one who writes most first. */
  members: Array<MemberStats>;
  name: string | null;
  /** Those of them without a message in this time. */
  silent: number;
  since: number;
};
/** The settings of a group that is about to be made. What you leave out stays as WhatsApp has it. */
export type GroupWishes = {
  approve_members?: boolean | null;
  members_can_add?: boolean | null;
  members_can_share_link?: boolean | null;
  only_admins_edit?: boolean | null;
  only_admins_send?: boolean | null;
  /** New members can read earlier messages. */
  share_history?: boolean | null;
};
/** What to bring over. */
export type History = {
  /** 1 to 365, 3 when left out. */
  days?: number | null;
  /** Leave pictures, videos, sounds and documents out. Their names are written instead. */
  skip_files?: boolean;
  /** Groups stay out of Chatwoot. */
  skip_groups?: boolean;
  /** Whose clock tells the days apart, such as `Europe/London`. UTC when left out. */
  timezone?: string | null;
};
export type Hits = {
  /** Newest first. */
  messages: Array<Message>;
  /** The names that are known of the chats and senders in this answer. */
  names: Record<string, string>;
  next_before: number | null;
};
/** Opening hours on the clock of a place. */
export type Hours = {
  /** 0 or 7 is Sunday, 6 is Saturday. Every day when left out. */
  days?: Array<number>;
  /** Such as `09:00`. */
  from: string;
  /** Turns it around: every time but these hours. For an away message. */
  outside?: boolean;
  /** Such as `Europe/London`. */
  timezone: string;
  /** Such as `17:00`. Earlier than `from` means the next morning. */
  until: string;
};
/** Opening hours on the clock of a place. */
export type HoursAnswer = {
  /** 0 or 7 is Sunday, 6 is Saturday. Every day when left out. */
  days: Array<number>;
  /** Such as `09:00`. */
  from: string;
  /** Turns it around: every time but these hours. For an away message. */
  outside: boolean;
  /** Such as `Europe/London`. */
  timezone: string;
  /** Such as `17:00`. Earlier than `from` means the next morning. */
  until: string;
};
/** What a phone shows beside a linked device. */
export type Icon = "chrome" | "firefox" | "safari" | "edge" | "opera" | "mac" | "windows";
export type ImportDevice = {
  /** The id of the file, from `media.upload`. */
  file: string;
  /** Another id for the device. It keeps its own when left out. */
  id?: string | null;
  /** The password it was sealed with. */
  password: string;
  /** Connect at once. Send `false` while the number still runs in its old place: WhatsApp allows it in one at a time. */
  start?: boolean;
};
/** A template at Meta that holds a whole message in its one blank. */
export type ImportantTemplate = {
  /** The language of the template as Meta writes it, such as `en` or `pt_BR`. */
  language: string;
  name: string;
};
export type Incident = {
  at: number;
  /** When WhatsApp wanted to end it. */
  ends_at: string | null;
  /** Whether it began. `false` when it was over. */
  held_back: boolean;
  reason: string | null;
};
/** What becomes of a call. The places are the names of its fields, such as `{{customer.phone}}` or `{{items.0.name}}`. */
export type Incoming = {
  /** The newest 10 calls, the newest first. Only when you read one incoming webhook. */
  calls?: Array<IncomingCall> | null;
  /** The message, with places in any of its texts. */
  content: ContentAnswer;
  created_at: number;
  device: string;
  has_secret: boolean;
  id: string;
  /** It cannot wait, such as a login code: it goes out at night too, and another way while the number is restricted. */
  important: boolean;
  /** How the newest call went. */
  last: LastCall | null;
  /** What you call it in lists. */
  name: string | null;
  /** What tells one call from another, such as `{{id}}`. The same value sends once, as long as its message is kept. */
  once_by: string | null;
  /** Sends only when each of these fields has this value, such as `{"status": "paid"}`. */
  only_when: Record<string, string>;
  /** Put the address of your gateway in front of it. Told only once, when it is made. */
  path?: string | null;
  /** Refuses every call that is not signed with it: HMAC-SHA256 of the body, in hex or base64. A secret that starts with `whsec_` or `v1,whsec_` needs no header, because Supabase, Clerk and others all sign the same way with it. */
  secret: string | null;
  /** The header with the signature, such as `X-Shopify-Hmac-Sha256`, `X-WC-Webhook-Signature` or `X-Hub-Signature-256`. */
  signature_header: string | null;
  /** Who gets the message: a phone number, a group, or a place such as `{{customer.phone}}`. A place gives a phone number with its country code, and never a group. */
  to: string;
};
/** A call that is kept, so that you see why it did not fit. */
export type IncomingCall = {
  at: number;
  /** The code of the error, or the places that got no value. */
  error: string | null;
  /** The fields it brought. A long value is cut at 80 characters. */
  fields: Record<string, string>;
  /** The places of the message that got no value. */
  missing: Array<string>;
  /** How many more fields it brought than are kept. */
  more: number;
  /** `sent`, `skipped` or `failed`. */
  state: string;
  /** Made with `incoming.test`. */
  test: boolean;
};
export type IncomingTried = {
  /** The id of the message, or nothing when `only_when` does not fit. */
  message: string | null;
};
/** What becomes of a call. The places are the names of its fields, such as `{{customer.phone}}` or `{{items.0.name}}`. */
export type IncomingWish = {
  /** The message, with places in any of its texts. */
  content: Content;
  /** It cannot wait, such as a login code: it goes out at night too, and another way while the number is restricted. */
  important?: boolean;
  /** What you call it in lists. */
  name?: string | null;
  /** What tells one call from another, such as `{{id}}`. The same value sends once, as long as its message is kept. */
  once_by?: string | null;
  /** Sends only when each of these fields has this value, such as `{"status": "paid"}`. */
  only_when?: Record<string, string>;
  /** Refuses every call that is not signed with it: HMAC-SHA256 of the body, in hex or base64. A secret that starts with `whsec_` or `v1,whsec_` needs no header, because Supabase, Clerk and others all sign the same way with it. */
  secret?: string | null;
  /** The header with the signature, such as `X-Shopify-Hmac-Sha256`, `X-WC-Webhook-Signature` or `X-Hub-Signature-256`. */
  signature_header?: string | null;
  /** Who gets the message: a phone number, a group, or a place such as `{{customer.phone}}`. A place gives a phone number with its country code, and never a group. */
  to: string;
};
export type InstallPlugin = {
  /** The only device it hears and uses. `*`, or nothing, for all of them. */
  device?: string | null;
  /** The id of a plugin from `plugins.catalog`. */
  from?: string | null;
  /** What it may do. `read` and `send` when you leave this out. */
  permissions?: Array<Scope> | null;
  /** Values for its fields, by name. */
  settings?: Record<string, unknown>;
  /** Or the plugin itself: one JavaScript file. */
  source?: string | null;
};
export type Invite = {
  link: string;
};
export type JoinRequest = {
  id: string;
  requested_at: number | null;
};
export type Joined = {
  group: string;
  /** True when an admin has to approve first. */
  waiting: boolean;
};
export type Key = {
  /** The only addresses it works from, such as `203.0.113.7` or `10.0.0.0/8`. Empty means all. */
  addresses?: Array<string>;
  created_at: number;
  /** The only devices this key may use. `shop-*` stands for all whose id begins so. Empty means all. */
  devices: Array<string>;
  expires_at: number | null;
  id: string;
  last_used_at?: number | null;
  /** What it may send, for a key that may not send everything. */
  limits: LimitsAnswer | null;
  name: string;
  permissions: Array<Scope>;
  /** So many requests a minute at most. The next one gets 429 and how long to wait. */
  requests_per_minute?: number | null;
};
export type Kind = "text" | "number" | "yes_no" | "secret" | "choice" | "zone" | "days" | "dates" | "time" | "group" | "url";
export type Label = {
  chats: Array<string>;
  color: number | null;
  id: string;
  /** `custom` for your own ones. `predefined`, `favorites`, `groups`, `unread` and `other` come from WhatsApp. */
  kind: string;
  name: string;
  /** Its place in the list on the phone. */
  order: number | null;
};
export type Language = "en" | "id" | "pt" | "es";
export type Last = {
  at: number;
  error: string | null;
  /** `delivered`, `waiting` or `failed`. */
  state: string;
  status: number | null;
};
/** Nothing of what was sent, because that is about a person. */
export type LastCall = {
  at: number;
  /** The code of the error, or the places that got no value. */
  error: string | null;
  /** `sent`, `skipped` or `failed`. */
  state: string;
};
export type Limits = {
  /** Each message waits until a person approves it. */
  approval?: boolean;
  /** The only hours in which it may send. */
  hours?: Hours | null;
  /** At most this many messages in 24 hours. */
  messages_per_day?: number | null;
  /** The only people and groups this key may write to. Everyone when left out. */
  only_to?: Array<Address>;
};
export type LimitsAnswer = {
  /** Each message waits until a person approves it. */
  approval: boolean;
  /** The only hours in which it may send. */
  hours: HoursAnswer | null;
  /** At most this many messages in 24 hours. */
  messages_per_day: number | null;
  /** The only people and groups this key may write to. Everyone when left out. */
  only_to: Array<Address>;
};
export type Line = {
  /** Unix seconds. */
  at: number;
  /** `warn` or `error`. */
  level: string;
  text: string;
  /** How often it came in a row. */
  times: number;
};
export type Link = {
  link: string;
};
export type LinkPage = {
  created_at: number;
  device: string;
  expires_at: number;
  /** When a number was linked with it. The link is used up then. */
  linked_at: number | null;
  name: string | null;
  /** Put the address of your gateway in front of it. Told only once, when the link is made. */
  path?: string | null;
  tries_left: number;
};
/** Which groups were linked or unlinked. */
export type Linked = {
  failed: Array<string>;
  groups: Array<string>;
};
/** A phone, a computer or a program that uses this number. */
export type LinkedDevice = {
  /** 0 is the phone. WhatsApp counts the others up and never uses a number again. */
  number: number;
  phone: boolean;
  /** This gateway. */
  this: boolean;
};
export type ListRow = {
  description?: string | null;
  /** Comes back in the webhook when someone picks this row. */
  id: string;
  title: string;
};
export type ListSection = {
  rows: Array<ListRow>;
  title?: string;
};
export type ListSectionAnswer = {
  rows: Array<ListRow>;
  title: string;
};
/** A proxy of the shared list and who goes through it. */
export type Listed = {
  added_at: number | null;
  /** Without its name and password. */
  address: string;
  devices: Array<string>;
  /** It stands in `WAVEPOST_PROXY`, so only a restart with other settings takes it away. */
  from_environment: boolean;
  id: string;
  /** So many numbers go through it at most. When every proxy is full, the numbers that are left go through the emptiest one all the same, and never without a proxy. */
  most: number | null;
};
/** Turns voice messages into text before the bot gets them. */
export type Listen = {
  /** Never shown again. Left out, the key of the bot counts when both are the same server. */
  key?: string | null;
  /** Such as `id`. Found by itself when left out. */
  language?: string | null;
  /** `whisper-1` when left out. */
  model?: string | null;
  /** A server with `/audio/transcriptions`, such as OpenAI, Groq or your own Whisper. `https://api.openai.com/v1` when left out. */
  url?: string | null;
};
/** Turns voice messages into text before the bot gets them. */
export type ListenAnswer = {
  /** Never shown again. Left out, the key of the bot counts when both are the same server. */
  key: string | null;
  /** Such as `id`. Found by itself when left out. */
  language: string | null;
  /** `whisper-1` when left out. */
  model: string | null;
  /** A server with `/audio/transcriptions`, such as OpenAI, Groq or your own Whisper. `https://api.openai.com/v1` when left out. */
  url: string | null;
};
/** The call a device is in, or the last one it was in. */
export type LiveCall = {
  answered_at: number | null;
  /** Opens the sound socket once, for clients that cannot send an API key. Only in the answer that starts the call. */
  audio_token?: string | null;
  /** `incoming` or `outgoing`. */
  direction: string;
  ended_at: number | null;
  id: string;
  muted: boolean;
  peer: string;
  /** The other side muted their microphone. */
  peer_muted: boolean;
  /** A file is playing. */
  playing: boolean;
  /** Why it ended: `hung_up`, `peer_hung_up`, `declined`, `no_answer`, `no_media`, `file_ended`, `socket_closed` or `failed`. */
  reason: string | null;
  /** Frames of 60 ms that arrived. */
  received_frames: number;
  received_pictures: number;
  recording: boolean;
  /** The finished recording, a stored file. */
  recording_id: string | null;
  /** Something louder than silence was heard in either direction. */
  sound_heard: boolean;
  started_at: number;
  state: State;
  video: boolean;
  video_token?: string | null;
};
export type LiveChannel = {
  channel: string;
  /** Why WhatsApp refused the last time. */
  error: string | null;
  /** When WhatsApp last agreed. Nothing before the first time. */
  renewed_at: number | null;
  /** When this server asks again. */
  renews_at: number;
  since: number;
};
/** A reaction or a vote. */
export type Mark = {
  at: number;
  message: string;
  /** The emoji, or the chosen options. */
  value: string;
};
export type Match = "starts_with" | "contains" | "exact" | "pattern";
/** A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself. */
export type Media = {
  base64?: string | null;
  id?: string | null;
  /** Found from the file itself when left out. */
  mime?: string | null;
  /** The file name people see. */
  name?: string | null;
  url?: string | null;
} | Blob;
/** A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself. */
export type MediaAnswer = {
  base64?: string | null;
  /** What the gateway found out about the file. */
  facts?: Facts | null;
  id?: string | null;
  /** Found from the file itself when left out. */
  mime?: string | null;
  /** The file name people see. */
  name?: string | null;
  url?: string | null;
};
export type MemberStats = {
  id: string;
  /** Their newest message here, also from before that time. Empty when WavePost has none. */
  last_at: number | null;
  /** Messages in this time. */
  messages: number;
  name: string | null;
  phone: string | null;
  /** `member`, `admin` or `owner`. */
  role: string;
};
export type Message = {
  /** For a status: how many people it was sent to. */
  audience?: number | null;
  chat: string;
  /** WhatsApp's hidden id of the person in this chat, when it is known. Only on one message at a time. */
  chat_lid?: string | null;
  /** Everything in the message, in the shape the send operations take. */
  content: ContentAnswer | null;
  created_at: number;
  /** Set when it was deleted for everyone. Its content is gone then. */
  deleted_at?: number | null;
  device_id: string;
  edited_at?: number | null;
  error: string | null;
  error_code: string | null;
  from_me: boolean;
  id: string;
  /** The type of `content`, such as `text`, `image` or `poll`. */
  kind: string;
  mentions?: Array<Address>;
  /** Your own data from the request that sent it. */
  metadata?: unknown;
  /** For a received message: the ad, the album or the message it came from. */
  origin?: Origin | null;
  /** The messages of an album. */
  parts?: Array<string>;
  /** Who reacted to it, and with what. */
  reactions?: Array<Reaction>;
  reply_to: string | null;
  send_at?: number | null;
  sender: string | null;
  /** `queued`, `sending`, `accepted`, `delivered`, `read` or `failed`. */
  state: string;
  /** The text, the caption or the question. */
  text: string | null;
  updated_at: number;
  /** The device that carried it, when it went another way than through this number. */
  via?: string | null;
  /** What it was written on, as far as its id tells: `android`, `iphone`, `web` or `desktop`. */
  written_on?: string | null;
};
export type Metrics = {
  /** Only when files are kept in a bucket. */
  bucket?: BucketMetrics | null;
  devices: Array<DeviceMetrics>;
  /** Faults in WavePost since the start. The log names the place of each. */
  faults: number;
  /** Only when a copy goes to MySQL or MariaDB. */
  mysql?: MirrorMetrics | null;
  /** Only when a copy goes to PostgreSQL. */
  postgres?: MirrorMetrics | null;
  requests: RequestMetrics;
  started_at: number;
  system: SystemMetrics;
  uptime_seconds: number;
  version: string;
  webhooks: WebhookMetrics;
};
export type MirrorMetrics = {
  /** Why the last attempt failed. Missing while all is well. */
  error?: string | null;
  /** Changed rows that are not in the copy yet. */
  waiting: number;
};
export type Mood = "good" | "attention" | "stopped";
export type NewBlast = {
  /** Leave out numbers that are not on WhatsApp instead of trying them. */
  check_numbers?: boolean;
  /** Every text in it may hold places such as `{{name}}`. `{{phone}}` always works. */
  content: Content;
  /** A table with a header line. The column `phone` is needed, every other column fills the place of its name. */
  csv?: string | null;
  /** The follow-up that starts for each person who got the message. Its first wait begins then. */
  follow_up?: string | null;
  /** The pause between two people, 1 to 86400. 5 when left out. Some variation is added. */
  interval_seconds?: number | null;
  /** Everyone in the chats with one of these labels, by id or name, beside the people named here. `{{name}}` is the name you know them by. */
  labels?: Array<string>;
  /** What you call the blast in lists. */
  name: string;
  /** The people, or use `csv`. */
  recipients?: Array<Person>;
  /** Or a tab of a Google Sheet that is connected with a webhook. It is read once, now. */
  sheet?: SheetTab | null;
  /** Ids of earlier blasts. Whoever got one of them, or is still in its line, is left out of this one. */
  skip_blasts?: Array<string>;
  /** Unix time in seconds. Starts now when left out. */
  starts_at?: number | null;
};
export type NewChatDay = {
  answered: number;
  /** Such as `2026-12-27`. */
  day: string;
  started: number;
};
/** How WhatsApp itself limits the new chats of a number. Chats that exist are never part of it. */
export type NewChatLimit = {
  /** New chats allowed until `renews_at`. */
  allowed: number | null;
  /** WhatsApp counts the new chats of this number. Many numbers have no such limit. */
  counted: boolean;
  /** WhatsApp refuses new chats of this number right now. */
  held_back: boolean;
  /** The word WhatsApp uses for the reason. */
  held_back_reason: string | null;
  held_back_until: number | null;
  left: number | null;
  renews_at: number | null;
  used: number | null;
  /** How far WhatsApp went with its warnings. */
  warning: NewChatWarning | null;
};
export type NewChatWarning = "first" | "second" | "used_up";
/** The people a number wrote to first, which is what WhatsApp watches. */
export type NewChats = {
  /** The most that WavePost allows in 24 hours now. Nothing means no limit. */
  allowed_per_day: number | null;
  allowed_per_minute: number | null;
  /** Each day in UTC, the newest first. Days without any are left out. */
  days: Array<NewChatDay>;
  /** When WhatsApp held new chats back, or let them through again, the newest first. */
  incidents: Array<Incident>;
  /** In the last 24 hours, without an answer so far. */
  unanswered_today: number;
};
export type NewCloudTemplate = {
  /** Let Meta put it into another category in place of refusing it. */
  allow_category_change?: boolean;
  /** `MARKETING`, `UTILITY` or `AUTHENTICATION`. */
  category: string;
  /** Its parts, in Meta's own form: `[{"type": "BODY", "text": "Hi {{1}}", "example": {"body_text": [["Ben"]]}}]`. */
  components: Array<unknown>;
  /** Such as `id` or `en_US`. */
  language: string;
  /** Small letters, digits and `_`. */
  name: string;
  /** `NAMED` when the fields have names, such as `{{order}}`. Numbers, such as `{{1}}`, when left out. */
  parameter_format?: string | null;
};
export type NewCode = {
  /** Also give a picture: `PNG` or `SVG`. `PNG` when left out. */
  picture?: string | null;
  /** What stands in the chat before the person sends it. */
  text: string;
};
export type NewFile = {
  file: Media;
};
export type NewFlow = {
  /** Such as `SIGN_UP`, `APPOINTMENT_BOOKING`, `CONTACT_US`, `SURVEY` or `OTHER`. */
  categories: Array<string>;
  /** Begin with a copy of this flow. */
  copy_of?: string | null;
  /** Where phones ask for the next screen. `cloud.flow_endpoint` shows the address of WavePost for it. */
  endpoint_uri?: string | null;
  /** Its screens, in Meta's Flow JSON. They can come later, with `cloud.set_flow_json`. */
  json?: unknown;
  /** What you call the flow. Customers do not see it. */
  name: string;
  /** Publish it at once. Its screens have to be free of errors for that. */
  publish?: boolean;
};
/** A few messages that go to a person one after the other, until the person answers. */
export type NewFollowUp = {
  /** What you call the follow-up in lists. */
  name: string;
  /** 1 to 20 messages, in their order. */
  steps: Array<FollowUpStep>;
};
export type NewId = {
  id: string;
};
export type NewKey = {
  /** The only addresses it works from, such as `203.0.113.7` or `10.0.0.0/8`. Empty means all. */
  addresses?: Array<string>;
  created_at: number;
  /** The only devices this key may use. `shop-*` stands for all whose id begins so. Empty means all. */
  devices: Array<string>;
  expires_at: number | null;
  id: string;
  last_used_at?: number | null;
  /** What it may send, for a key that may not send everything. */
  limits: LimitsAnswer | null;
  name: string;
  permissions: Array<Scope>;
  /** So many requests a minute at most. The next one gets 429 and how long to wait. */
  requests_per_minute?: number | null;
  /** Shown once. Only a hash is stored. */
  secret: string;
};
export type NewLinkPage = {
  /** How long the link works, from 1 to 168 hours. 24 when you leave it out. */
  hours?: number | null;
  /** Who asks for the number, such as the name of your company. The page shows it. */
  name?: string | null;
  /** How many times somebody may ask for codes, from 1 to 20. 5 when you leave it out. */
  tries?: number | null;
};
/** A login code to send. WavePost makes the code itself. */
export type NewLoginCode = {
  /** The name of your app, for the text. */
  app?: string | null;
  /** How many digits, 4 to 8. 6 when left out. */
  digits?: number | null;
  /** How long it works, 1 to 60 minutes. 5 when left out. */
  minutes?: number | null;
  /** Your own text, in any language, with `{{code}}` in it. `{{app}}` and `{{minutes}}` are filled in too. From a number on the official API people get the words of Meta's template in its place. */
  text?: string | null;
  /** The phone number with its country code. */
  to: Address;
};
/** One time a business is open, as it is asked for. */
export type NewOpening = {
  /** Minutes after midnight. Only for `specific_hours`. */
  closes?: number | null;
  /** `mon` to `sun`. */
  day: string;
  /** `specific_hours`, `open_24h` or `appointment_only`. */
  mode: string;
  /** Minutes after midnight. Only for `specific_hours`. */
  opens?: number | null;
};
/** A piece of WhatsApp's own protocol. */
export type Node = {
  attrs?: Record<string, string>;
  /** Bytes inside as base64, in place of pieces. */
  base64?: string | null;
  /** The pieces inside. */
  children?: Array<Node>;
  /** Such as `iq` or `presence`. */
  tag: string;
  /** A text inside, in place of pieces. */
  text?: string | null;
};
export type NodeAnswer = {
  /** What WhatsApp answered, for an `iq`. */
  answer: Node | null;
  /** The id it was sent with. */
  id: string | null;
};
/** What happens when the person does not answer. */
export type Nudge = {
  after_minutes?: number;
  /** Given to the bot as if the person had written it, so that a flow goes on. */
  tell_bot?: string | null;
  /** Sent to the person. */
  text?: string | null;
};
/** What happens when the person does not answer. */
export type NudgeAnswer = {
  after_minutes: number;
  /** Given to the bot as if the person had written it, so that a flow goes on. */
  tell_bot: string | null;
  /** Sent to the person. */
  text: string | null;
};
export type Offer = {
  /** Use the saved key of this bot, when you leave the key out. */
  bot?: string | null;
  /** A service of the type `openai`. Its `model` may be left out. */
  service: Service;
};
/** A label as it stands next to a chat. */
export type OnChat = {
  color: number | null;
  id: string;
  name: string;
};
export type OpenaiApi = "chat" | "responses";
export type Opening = {
  closes: number | null;
  /** `mon` to `sun`. */
  day: string;
  /** `specific_hours`, `open_24h` or `appointment_only`. */
  mode: string;
  /** Minutes after midnight. */
  opens: number | null;
};
export type OptOut = {
  at: number;
  chat: string;
  /** `message` when the person asked for it, `api` when you set it. */
  source: string;
};
export type Order = {
  created_at: number | null;
  lines: Array<OrderLine>;
  subtotal: Price | null;
  total: Price | null;
};
export type OrderLine = {
  id: string | null;
  name: string | null;
  price: Price | null;
  quantity: number | null;
};
/** How far an order is. */
export type OrderStep = "pending" | "processing" | "partially_shipped" | "shipped" | "completed" | "canceled";
/** Where a received message came from and what it belongs to. The names are those of GOWA's webhooks. */
export type Origin = {
  /** How many pictures and videos follow, on the message that opens an album. */
  album?: AlbumSize | null;
  /** The message that opened the album this picture is in. */
  album_id?: string | null;
  /** On an answer of Meta AI, which grows while it is written: `false` while more words follow, `true` when it is whole. */
  complete?: boolean | null;
  /** The way into the chat, such as `entry_point_conversion_source` and `entry_point_conversion_app`. */
  conversion?: Record<string, unknown>;
  /** Seconds until it disappears. */
  expiration?: number | null;
  forwarded?: boolean;
  /** How many times it was forwarded. */
  forwarding_score?: number | null;
  /** It was posted in the status of the group, not written in its chat. */
  group_status?: boolean;
  /** The picture that this short video belongs to: a live or motion photo comes as two messages. */
  motion_of?: string | null;
  /** The text it answers. */
  quoted_body?: string | null;
  /** What kind of message the answered one was, such as `image`. A picture without words has nothing else to show. */
  quoted_type?: string | null;
  /** The Meta ad that started the chat: `ctwa_clid`, `source_id`, `source_url`, `source_app`, `ad_title`, `ad_body` and more. */
  referral?: Record<string, unknown>;
  replied_to_sender?: string | null;
  /** It answers a status, not a message in the chat. */
  replied_to_status?: boolean;
  /** The number of a post in a channel. Its file, its counts and the posts before it are asked for with it. */
  server_id?: number | null;
};
/** The bucket of a device, without its secret. */
export type OwnBucket = {
  bucket: string | null;
  endpoint: string | null;
  /** Why the last copy failed. Missing while all is well. */
  error?: string | null;
  /** How many files went there so far. */
  files: number;
  key_id: string | null;
  prefix: string | null;
  region: string | null;
  /** Files of messages since this moment are copied. */
  since: number | null;
};
export type Page = {
  /** Newest first. */
  entries: Array<Entry>;
  next_before: number | null;
};
export type PairCode = {
  /** Type it on the phone under Linked devices, Link with phone number. */
  code: string;
};
export type Participant = {
  id: string;
  /** The label that stands next to this person in the group. */
  label?: string | null;
  lid: string | null;
  phone: string | null;
  /** `member`, `admin` or `owner`. */
  role: string;
  username: string | null;
};
/** What `navigator.credentials.get()` gave, with its bytes in base64url. */
export type PasskeyAnswer = {
  /** The id of the message, from the answer to sending it or from an event. */
  id: string;
  /** As the browser gives it. */
  rawId: string;
  /** As the browser gives it. */
  response: PasskeyProof;
  /** As the browser gives it: `public-key`. */
  type: string;
};
export type PasskeyProof = {
  authenticatorData: string;
  clientDataJSON: string;
  signature: string;
  userHandle?: string | null;
};
/** Where linking with a passkey stands. */
export type PasskeyStep = {
  /** The options for `navigator.credentials.get()` in the browser, on a page of web.whatsapp.com. */
  challenge: unknown;
  /** Compare it with the phone. */
  code: string | null;
  /** Why the last try failed. */
  error: string | null;
  /** True when WhatsApp needs no comparison. */
  skip_code: boolean;
  /** `none`, `awaiting_response` or `awaiting_confirmation`. */
  status: string;
};
export type Pause = {
  /** What went wrong the last time. */
  error: string;
  /** When it is tried again. */
  next_at: number;
  since: number;
};
/** One way to pay a bill. */
export type Pay = {
  key: string;
  key_type: PixKind;
  /** Who gets the money, as people see it. */
  name: string;
  type: "pix";
} | {
  code: string;
  key: string;
  key_type: PixKind;
  name: string;
  type: "pix_code";
} | {
  type: "link";
  url: string;
} | {
  number: string;
  type: "boleto";
} | {
  settings: unknown;
  type: "other";
};
export type Period = {
  /** When it began, in Unix seconds. */
  at: number;
  received: number;
  sent: number;
};
export type Person = {
  to: string;
  /** Values for the places in the message, such as `{"name": "Ana"}`. */
  variables?: Record<string, string>;
};
export type PersonAnswer = {
  about: string | null;
  business_name: string | null;
  /** The numbers of the linked devices. 0 is the phone. */
  device_numbers: Array<number>;
  /** How many devices this account uses. */
  devices: number;
  id: string;
  is_business: boolean;
  lid: string | null;
  phone: string | null;
  picture_id: string | null;
  username: string | null;
  /** How far WhatsApp vouches for the name of a business: `high` or `low`. Nothing when it does not say. */
  verified_level?: string | null;
};
export type Phone = {
  /** The number to link, with country code. */
  phone: string;
};
export type Picture = {
  id: string | null;
  /** Why there is no address: `none` or `hidden`. */
  reason?: string | null;
  /** Nothing when there is no picture, or when privacy settings hide it. `reason` says which of the two. */
  url: string | null;
};
export type Pin = {
  /** 6 digits. Meta asks for them whenever this number is registered again. */
  pin: string;
};
/** What a Pix key is. */
export type PixKind = "cpf" | "cnpj" | "email" | "phone" | "random";
export type Place = {
  address?: string | null;
  latitude: number;
  longitude: number;
  name?: string | null;
};
/** What to send and when. */
export type Plan = {
  /** A bot begins a conversation at that time, in place of a message. */
  bot?: Begin | null;
  /** What to send. Leave it out when a bot begins instead. */
  content?: Content | null;
  /** For a monthly repeat, 1 to 31. A shorter month uses its last day. */
  day_of_month?: number | null;
  /** No more after this moment, in Unix seconds. */
  ends_at?: number | null;
  extras?: Extras;
  /** The first time, in Unix seconds. */
  first_at: number;
  /** Stop after this many messages. */
  most?: number | null;
  /** Your own name for it. */
  name?: string | null;
  /** How often it goes out again. Without it, once. */
  repeat?: Repeat;
  /** The clock the repeats follow, such as `Europe/London`. Summer time is taken into account. UTC when left out. */
  timezone?: string | null;
  to: Destination;
  /** For a weekly repeat: 0 or 7 is Sunday, 6 is Saturday. The day of `first_at` when left out. */
  weekdays?: Array<number>;
};
/** What a plugin says about itself. */
export type Plugin = {
  about: string;
  created_at: number;
  /** The only device it hears and uses. Nothing for all of them. */
  device: string | null;
  /** The events it hears, with `message.*` for a group of them. */
  events: Array<string>;
  fields: Array<PluginField>;
  id: string;
  /** Why its last run failed. Nothing once a run ends well again, or after its settings changed. */
  last_error: string | null;
  last_error_at: number | null;
  last_sent_at: number | null;
  name: string;
  paused: boolean;
  /** Why WavePost paused it. Nothing when you did. */
  paused_because: string | null;
  /** What it may do. */
  permissions: Array<Scope>;
  /** The secrets that are filled in, by name. */
  secrets: Array<string>;
  /** How many messages it has sent since it was installed. */
  sent: number;
  /** Without the secrets. */
  settings: Record<string, unknown>;
  /** Of its source. */
  sha256: string;
  updated_at: number;
  version: string;
  /** The settings that have to be filled in before it does anything. */
  waits_for: Array<string>;
};
/** One setting of a plugin. */
export type PluginField = {
  about: string | null;
  choices: Array<string>;
  kind: Kind;
  label: string;
  /** The plugin does nothing before this is filled in. */
  must: boolean;
  name: string;
};
/** What a plugin says about itself. */
export type PluginHead = {
  about: string;
  /** The events it hears, with `message.*` for a group of them. */
  events: Array<string>;
  fields: Array<PluginField>;
  id: string;
  name: string;
  version: string;
};
export type PluginLine = {
  at: number;
  text: string;
};
/** Since the start of WavePost. */
export type PluginLog = {
  /** Events it never heard, because 200 others were already waiting for it. */
  dropped: number;
  /** The last 50 lines, the oldest first. */
  lines: Array<PluginLine>;
};
export type Presence = "online" | "offline";
/** What a blast would do, without sending anything. */
export type Preview = {
  /** At most 100. */
  errors: Array<RowError>;
  estimated_seconds: number;
  /** Left out because of `skip_blasts`. */
  had_earlier: number;
  invalid: number;
  opted_out: number;
  /** The first three messages as the people would get them. */
  samples: Array<Sample>;
  total: number;
  valid: number;
  variables: Array<string>;
};
export type Price = {
  /** In thousandths: 12500 is 12.5. */
  amount_1000: number;
  currency: string | null;
};
/** Nothing where WhatsApp did not name the setting. */
export type Privacy = {
  about: PrivacyValue | null;
  calls: PrivacyValue | null;
  defense: PrivacyValue | null;
  group_add: PrivacyValue | null;
  last_seen: PrivacyValue | null;
  messages: PrivacyValue | null;
  online: PrivacyValue | null;
  picture: PrivacyValue | null;
  read_receipts: PrivacyValue | null;
  /** Who sees the statuses this number posts from the phone. It can only be changed there. Nothing until the phone told it. */
  status: PrivacyValue | null;
  /** The people on the list behind `status`: those who see the statuses, or with `contacts_except` those who do not. */
  status_people?: Array<string>;
  stickers: PrivacyValue | null;
};
/** Choose whether the phone and all linked devices of this number make previews of links. */
export type PrivacyLinkPreviews = {
  /** `true` makes previews, `false` stops them. */
  on: boolean;
};
/** Set the timer that new chats begin with. 0 lets messages stay. */
export type PrivacyNewChats = {
  /** 0, 86400, 604800 or 7776000. */
  seconds: number;
};
export type PrivacyValue = "everyone" | "contacts" | "nobody" | "contacts_except" | "chosen_contacts" | "chosen_list" | "same_as_last_seen" | "known" | "off" | "on";
export type Product = {
  /** The number the business itself uses. */
  code: string | null;
  description: string | null;
  hidden: boolean;
  id: string;
  in_stock: boolean | null;
  name: string | null;
  pictures: Array<string>;
  price: Price | null;
  /** What WhatsApp decided about it: `approved`, `pending` or `rejected`. Nobody sees it before it is approved. */
  review: string | null;
  sale_price: Price | null;
  url: string | null;
};
/** Products of one catalog under one heading. */
export type ProductGroup = {
  /** The ids of the products, from `business.products`. */
  products: Array<string>;
  title?: string;
};
/** Products of one catalog under one heading. */
export type ProductGroupAnswer = {
  /** The ids of the products, from `business.products`. */
  products: Array<string>;
  title: string;
};
export type Products = {
  next: string | null;
  products: Array<Product>;
};
/** Show this number as online or offline. While it is online, its phone stays silent for new messages. */
export type ProfilePresence = {
  /** Whether people see this number as online. */
  presence: Presence;
};
/** Change the about text. */
export type ProfileSetAbout = {
  /** The line under the name. Empty takes it away. */
  about?: string;
};
/** Change the name other people see. */
export type ProfileSetName = {
  /** The name people see who have not saved this number. */
  name: string;
};
/** Set a short text status with an emoji that can end by itself. */
export type ProfileSetNote = {
  /** One emoji beside the note. */
  emoji?: string | null;
  /** How long the note stays. Without it, until you remove it. */
  ends_after_seconds?: number | null;
  /** The note people see at the picture of this number. */
  text: string;
};
/** Change the profile picture. */
export type ProfileSetPicture = {
  picture: Media;
};
export type Progress = {
  chats: number;
  chats_done: number;
  chats_failed: number;
  current_chat: string | null;
  ended_at: number | null;
  error: string | null;
  messages: number;
  messages_done: number;
  messages_failed: number;
  started_at: number | null;
  /** `idle`, `running`, `completed` or `failed`. */
  state: string;
};
export type ProxyInfo = {
  /** It goes without any proxy, whatever the shared list holds. */
  direct: boolean;
  /** The proxy it goes through: its own, or the one for the whole server. */
  in_use: string | null;
  /** The device's own proxy, without its name and password. */
  proxy: string | null;
  /** Whether the device was connected and now connects again. */
  reconnected: boolean;
};
/** What a trial of a proxy found. */
export type ProxyTried = {
  error: string | null;
  /** The address the proxy leaves from, and its country. */
  exit: Exit | null;
  reachable: boolean;
  /** The HTTP status WhatsApp Web answered with. */
  status: number | null;
  took_ms: number;
};
export type Purge = {
  /** Only tell which ones it would delete. Send `false` to delete them. */
  dry_run?: boolean;
  /** Numbers that sent and got nothing for so many days, and that are not connected now. */
  unused_days: number;
};
export type Purged = {
  devices: Array<Unused>;
  /** Nothing was deleted. This is only the list. */
  dry_run: boolean;
};
export type Reaction = {
  at: number;
  emoji: string;
  sender: string;
};
/** One person and how far the message got with them. */
export type Reader = {
  /** Unix seconds. Empty when WhatsApp told only a later step. */
  delivered_at: number | null;
  id: string;
  name?: string | null;
  /** Only for voice notes. */
  played_at: number | null;
  /** Stays empty for people who switched their read receipts off. */
  read_at: number | null;
};
export type Readers = {
  /** How many people the message reached, those who read it included. */
  delivered: number;
  /** The newest first. */
  people: Array<Reader>;
  played: number;
  /** How many people read it. For a status these are its viewers. */
  read: number;
};
/** A stored file. Use its id as `{"id": ...}` wherever an operation takes a file. */
export type Ready = {
  animated?: boolean;
  height?: number | null;
  id: string;
  mime: string;
  /** How many pages a document has. */
  pages?: number | null;
  seconds?: number | null;
  /** SHA-256 of a received file, in base64. */
  sha256?: string | null;
  size: number;
  /** A small JPEG in base64. */
  thumbnail?: string | null;
  /** 64 steps of loudness in base64. */
  waveform?: string | null;
  width?: number | null;
};
export type Recipient = {
  error: string | null;
  message_id: string | null;
  n: number;
  /** When it went to WhatsApp. */
  sent_at: number | null;
  /** `pending`, `sending`, `sent`, `delivered`, `read`, `failed`, `skipped` or `cancelled`. */
  status: string;
  to: string;
  variables: Record<string, string>;
};
/** The program that carries the messages of a device. */
export type Relay = {
  gateway: string | null;
  name: string | null;
  number: string;
  /** Only in the answer to `relay.connect`. Nothing shows it again. */
  secret?: string | null;
  since: number;
  url: string;
};
/** A message that somebody wrote to this device. */
export type RelayMessage = {
  /** When it was written, in unix seconds. Now when left out. */
  at?: number | null;
  /** What it says, in the form that messages have everywhere here, such as `{"type": "text", "text": "Hi"}`. */
  content: Content;
  /** Who wrote it: a phone number with country code. */
  from: Address;
  /** The address of the group it was written in. Left out for a message to this device alone. */
  group?: Address | null;
  /** Your own id of the message, up to 128 characters. The same id is taken once, so you can safely send it again. */
  id?: string | null;
  /** The name of the person who wrote it. */
  name?: string | null;
  /** The id of the message it answers. */
  reply_to?: string | null;
};
export type RelayState = "delivered" | "read" | "failed" | "played";
/** How far messages of this device got. */
export type RelayStatus = {
  /** When it happened, in unix seconds. Now when left out. */
  at?: number | null;
  /** Who got or read it. Needed for a message in a group. */
  from?: Address | null;
  /** The ids that WavePost gave with the messages, up to 100. */
  ids: Array<string>;
  /** Why a message failed, in a sentence. */
  reason?: string | null;
  /** What became of them. */
  state: RelayState;
};
/** The id a message has here. */
export type RelayTaken = {
  id: string;
};
/** It has no `Debug`, so the secret cannot end up in a log. */
export type RelayWish = {
  /** Where your program reaches this gateway, such as `https://wavepost.example.com`. It stands in front of the links to files. */
  gateway?: string | null;
  /** The name of the device as others see it. */
  name?: string | null;
  /** The phone number that this device stands for, with country code. */
  number: Address;
  /** Signs every request in the header `X-Hub-Signature-256`, as webhooks are signed. WavePost makes one when you give none. */
  secret?: string | null;
  /** Where your program takes messages. Each one arrives as a POST with a JSON body. */
  url: string;
};
export type Release = {
  /** The page that says what is new in it. */
  page: string;
  version: string;
};
export type Repeat = "once" | "hourly" | "daily" | "weekly" | "monthly";
export type Report = {
  message_id: string;
  reporters: Array<string>;
};
export type RequestCode = {
  /** Whether the code comes by SMS or in a call. */
  by: CodeBy;
  /** The language of the message or the voice, such as `id` or `en_US`. */
  language: string;
};
export type RequestMetrics = {
  answered: number;
  /** Answers from 500 on. */
  failed: number;
  /** Answers from 400 to 499, for a request with a fault or without permission. */
  refused: number;
  /** Time spent on all of them together. */
  seconds: number;
};
export type Resent = {
  count: number;
};
export type Resynced = {
  /** The lists that are up to date now. */
  done: Array<string>;
  /** The lists that could not be fetched. Try again later. */
  failed: Array<string>;
};
export type RowError = {
  error: string;
  phone: string;
  /** The line in the CSV, or the place in `recipients` counted from 1. */
  row: number;
};
/** When a message arrives that fits, do this. Rules are tried in the order they were made. */
export type Rule = {
  chats: Where;
  /** The same person sets this rule off once in this time. 60 when left out, so two robots cannot chat for ever. */
  cooldown_seconds: number | null;
  created_at: number;
  /** Only the first message a person ever sends, for a welcome. */
  first_only: boolean;
  /** Start this follow-up for the person. Nothing changes for somebody who is in the middle of it. */
  follow_up: string | null;
  forward_to: Address | null;
  /** Only messages from these people. */
  from: Array<Address>;
  /** Try the rules after this one too. */
  go_on: boolean;
  hits: number;
  hours: HoursAnswer | null;
  id: string;
  /** Only messages of these kinds, such as `voice` or `image`. Every kind when left out. */
  kinds: Array<string>;
  /** Put this label on the chat. */
  label: string | null;
  last_at: number | null;
  mark_read: boolean;
  match: Match;
  /** So many automatic answers one chat gets in an hour, and three times as many in a day. After that the rule is quiet there, because another robot is probably answering it. 20 when left out, 0 means no limit. */
  most_answers_per_hour: number | null;
  name: string;
  paused: boolean;
  /** Quote the message in the reply. */
  quote: boolean;
  react: string | null;
  /** `{{name}}`, `{{phone}}` and `{{text}}` are filled in. */
  reply: ContentAnswer | null;
  /** Show "typing" for this long before the reply. At most 30. */
  typing_seconds: number;
  /** Upper and lower case count as the same. Empty means every message. */
  words: Array<string>;
};
export type Sample = {
  content: ContentAnswer;
  to: string;
};
export type Say = {
  /** From 0.25 to 4. 1 is normal. */
  speed?: number | null;
  /** At most 4096 characters. */
  text: string;
  /** One of `speech.voices`. The one of the server's settings when left out. */
  voice?: string | null;
};
export type Scan = {
  /** The text to draw as a QR code. */
  code: string | null;
  expires_at: number | null;
  /** True when the number is linked and there is nothing to scan. */
  linked: boolean;
  /** A picture of the code that needs no API key, until the code expires. */
  picture: string | null;
  /** The same picture as an SVG, sharp at every size. */
  svg: string | null;
};
/** What to send and when. */
export type Schedule = {
  /** A bot begins a conversation at that time, in place of a message. */
  bot?: Begin | null;
  /** What to send. Leave it out when a bot begins instead. */
  content?: ContentAnswer | null;
  created_at: number;
  /** For a monthly repeat, 1 to 31. A shorter month uses its last day. */
  day_of_month: number | null;
  /** No more after this moment, in Unix seconds. */
  ends_at: number | null;
  extras: Extras;
  /** The first time, in Unix seconds. */
  first_at: number;
  id: string;
  last_error: string | null;
  last_message_id: string | null;
  last_run_at: number | null;
  /** Stop after this many messages. */
  most: number | null;
  /** Your own name for it. */
  name: string | null;
  next_run_at: number | null;
  repeat: Repeat;
  runs: number;
  /** `active`, `paused`, `completed`, `failed` or `cancelled`. */
  status: string;
  /** The clock the repeats follow, such as `Europe/London`. Summer time is taken into account. UTC when left out. */
  timezone: string | null;
  to: Destination;
  /** The person or group it writes to, when their name is known. Only in the list. */
  to_name?: string | null;
  updated_at: number;
  /** For a weekly repeat: 0 or 7 is Sunday, 6 is Saturday. The day of `first_at` when left out. */
  weekdays: Array<number>;
};
/** What a key may do. A key holds any set of these. */
export type Scope = "read" | "send" | "manage" | "privacy" | "delete" | "session" | "admin" | "files";
/** Whether somebody is online now. */
export type Seen = {
  /** Unix time in seconds. Empty when the person hides it. */
  last_seen: number | null;
  /** `online`, `offline`, or `unknown` when WhatsApp says nothing: the person hides it, or never wrote with this number. */
  state: string;
};
/** What came out of a message this number sent to itself. */
export type SelfTest = {
  at: number;
  error: string | null;
  ok: boolean;
  /** The first connection gave no answer, so a new one was opened. */
  reconnected: boolean;
  /** Until WhatsApp answered. */
  took_ms: number;
};
/** Send several images and videos as one album. */
export type SendAlbum = {
  /** Send it at once, also outside the sending hours of this device. For a login code, for example. */
  any_hour?: boolean;
  /** A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone. */
  by_person?: boolean;
  /** The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay. */
  disappearing_seconds?: number | null;
  /** Show the message as forwarded. */
  forwarded?: boolean;
  /** Your own id for this message, made with `messages.new_id`. One is made up when you leave it out. */
  id?: string | null;
  /** This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`. */
  important?: boolean;
  /** 2 to 30 images or videos. */
  items: Array<AlbumItem>;
  /** Mention everyone in the group without listing them. */
  mention_all?: boolean;
  /** People to mention. Write `@` and their number in the text where the name should appear. */
  mentions?: Array<Address>;
  /** Your own data about this message. It comes back with the message and in its webhooks. */
  metadata?: unknown;
  /** The id of the message this one answers. */
  reply_to?: string | null;
  /** Unix time in seconds to send the message at. It is sent at once when left out. */
  send_at?: number | null;
  /** Phone number with country code, a username such as `@demo`, or the address of a group or channel. */
  to: Destination;
  /** Show "typing" for this many seconds first, or "recording" before a voice note. At most 60. */
  typing_seconds?: number | null;
  /** Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk. */
  wait_seconds?: number;
};
/** A message of any kind. `type` says which one. */
export type SendAny = {
  /** Send it at once, also outside the sending hours of this device. For a login code, for example. */
  any_hour?: boolean;
  /** A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone. */
  by_person?: boolean;
  /** The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay. */
  disappearing_seconds?: number | null;
  /** Show the message as forwarded. */
  forwarded?: boolean;
  /** Your own id for this message, made with `messages.new_id`. One is made up when you leave it out. */
  id?: string | null;
  /** This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`. */
  important?: boolean;
  /** Show a preview of the first link in the text. */
  link_preview?: boolean;
  /** Mention everyone in the group without listing them. */
  mention_all?: boolean;
  /** People to mention. Write `@` and their number in the text where the name should appear. */
  mentions?: Array<Address>;
  /** Your own data about this message. It comes back with the message and in its webhooks. */
  metadata?: unknown;
  /** The id of the message this one answers. */
  reply_to?: string | null;
  /** Unix time in seconds to send the message at. It is sent at once when left out. */
  send_at?: number | null;
  text: string;
  /** Phone number with country code, a username such as `@demo`, or the address of a group or channel. */
  to: Destination;
  type: "text";
  /** Show "typing" for this many seconds first, or "recording" before a voice note. At most 60. */
  typing_seconds?: number | null;
  /** Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk. */
  wait_seconds?: number;
} | {
  /** Send it at once, also outside the sending hours of this device. For a login code, for example. */
  any_hour?: boolean;
  /** A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone. */
  by_person?: boolean;
  description?: string | null;
  /** The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay. */
  disappearing_seconds?: number | null;
  /** Show the message as forwarded. */
  forwarded?: boolean;
  /** Your own id for this message, made with `messages.new_id`. One is made up when you leave it out. */
  id?: string | null;
  /** This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`. */
  important?: boolean;
  /** Mention everyone in the group without listing them. */
  mention_all?: boolean;
  /** People to mention. Write `@` and their number in the text where the name should appear. */
  mentions?: Array<Address>;
  /** Your own data about this message. It comes back with the message and in its webhooks. */
  metadata?: unknown;
  picture?: Media | null;
  /** The id of the message this one answers. */
  reply_to?: string | null;
  /** Unix time in seconds to send the message at. It is sent at once when left out. */
  send_at?: number | null;
  /** Text above the link. */
  text?: string | null;
  title?: string | null;
  /** Phone number with country code, a username such as `@demo`, or the address of a group or channel. */
  to: Destination;
  type: "link";
  /** Show "typing" for this many seconds first, or "recording" before a voice note. At most 60. */
  typing_seconds?: number | null;
  url: string;
  /** Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk. */
  wait_seconds?: number;
} | {
  /** Send it at once, also outside the sending hours of this device. For a login code, for example. */
  any_hour?: boolean;
  /** A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone. */
  by_person?: boolean;
  caption?: string | null;
  /** Shrink it to 1600 pixels first, like the phone app does. */
  compress?: boolean;
  /** The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay. */
  disappearing_seconds?: number | null;
  file: Media;
  /** Show the message as forwarded. */
  forwarded?: boolean;
  /** Your own id for this message, made with `messages.new_id`. One is made up when you leave it out. */
  id?: string | null;
  /** This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`. */
  important?: boolean;
  /** Mention everyone in the group without listing them. */
  mention_all?: boolean;
  /** People to mention. Write `@` and their number in the text where the name should appear. */
  mentions?: Array<Address>;
  /** Your own data about this message. It comes back with the message and in its webhooks. */
  metadata?: unknown;
  /** The id of the message this one answers. */
  reply_to?: string | null;
  /** Unix time in seconds to send the message at. It is sent at once when left out. */
  send_at?: number | null;
  /** Phone number with country code, a username such as `@demo`, or the address of a group or channel. */
  to: Destination;
  type: "image";
  /** Show "typing" for this many seconds first, or "recording" before a voice note. At most 60. */
  typing_seconds?: number | null;
  view_once?: boolean;
  /** Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk. */
  wait_seconds?: number;
} | {
  /** Send it at once, also outside the sending hours of this device. For a login code, for example. */
  any_hour?: boolean;
  /** A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone. */
  by_person?: boolean;
  caption?: string | null;
  /** Shrink it to 1280 pixels first, like the phone app does. */
  compress?: boolean;
  /** The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay. */
  disappearing_seconds?: number | null;
  file: Media;
  /** Show the message as forwarded. */
  forwarded?: boolean;
  /** Your own id for this message, made with `messages.new_id`. One is made up when you leave it out. */
  id?: string | null;
  /** This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`. */
  important?: boolean;
  /** Mention everyone in the group without listing them. */
  mention_all?: boolean;
  /** People to mention. Write `@` and their number in the text where the name should appear. */
  mentions?: Array<Address>;
  /** Your own data about this message. It comes back with the message and in its webhooks. */
  metadata?: unknown;
  /** The id of the message this one answers. */
  reply_to?: string | null;
  /** Unix time in seconds to send the message at. It is sent at once when left out. */
  send_at?: number | null;
  /** Phone number with country code, a username such as `@demo`, or the address of a group or channel. */
  to: Destination;
  type: "video";
  /** Show "typing" for this many seconds first, or "recording" before a voice note. At most 60. */
  typing_seconds?: number | null;
  view_once?: boolean;
  /** Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk. */
  wait_seconds?: number;
} | {
  /** Send it at once, also outside the sending hours of this device. For a login code, for example. */
  any_hour?: boolean;
  /** A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone. */
  by_person?: boolean;
  caption?: string | null;
  /** The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay. */
  disappearing_seconds?: number | null;
  file: Media;
  /** Show the message as forwarded. */
  forwarded?: boolean;
  /** Your own id for this message, made with `messages.new_id`. One is made up when you leave it out. */
  id?: string | null;
  /** This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`. */
  important?: boolean;
  /** Mention everyone in the group without listing them. */
  mention_all?: boolean;
  /** People to mention. Write `@` and their number in the text where the name should appear. */
  mentions?: Array<Address>;
  /** Your own data about this message. It comes back with the message and in its webhooks. */
  metadata?: unknown;
  /** The id of the message this one answers. */
  reply_to?: string | null;
  /** Unix time in seconds to send the message at. It is sent at once when left out. */
  send_at?: number | null;
  /** Phone number with country code, a username such as `@demo`, or the address of a group or channel. */
  to: Destination;
  type: "gif";
  /** Show "typing" for this many seconds first, or "recording" before a voice note. At most 60. */
  typing_seconds?: number | null;
  /** Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk. */
  wait_seconds?: number;
} | {
  /** Send it at once, also outside the sending hours of this device. For a login code, for example. */
  any_hour?: boolean;
  /** A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone. */
  by_person?: boolean;
  /** The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay. */
  disappearing_seconds?: number | null;
  file: Media;
  /** Show the message as forwarded. */
  forwarded?: boolean;
  /** Your own id for this message, made with `messages.new_id`. One is made up when you leave it out. */
  id?: string | null;
  /** This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`. */
  important?: boolean;
  /** Mention everyone in the group without listing them. */
  mention_all?: boolean;
  /** People to mention. Write `@` and their number in the text where the name should appear. */
  mentions?: Array<Address>;
  /** Your own data about this message. It comes back with the message and in its webhooks. */
  metadata?: unknown;
  /** The id of the message this one answers. */
  reply_to?: string | null;
  /** Unix time in seconds to send the message at. It is sent at once when left out. */
  send_at?: number | null;
  /** Phone number with country code, a username such as `@demo`, or the address of a group or channel. */
  to: Destination;
  type: "video_note";
  /** Show "typing" for this many seconds first, or "recording" before a voice note. At most 60. */
  typing_seconds?: number | null;
  /** Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk. */
  wait_seconds?: number;
} | {
  /** Send it at once, also outside the sending hours of this device. For a login code, for example. */
  any_hour?: boolean;
  /** A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone. */
  by_person?: boolean;
  /** The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay. */
  disappearing_seconds?: number | null;
  file: Media;
  /** Show the message as forwarded. */
  forwarded?: boolean;
  /** Your own id for this message, made with `messages.new_id`. One is made up when you leave it out. */
  id?: string | null;
  /** This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`. */
  important?: boolean;
  /** Mention everyone in the group without listing them. */
  mention_all?: boolean;
  /** People to mention. Write `@` and their number in the text where the name should appear. */
  mentions?: Array<Address>;
  /** Your own data about this message. It comes back with the message and in its webhooks. */
  metadata?: unknown;
  /** The id of the message this one answers. */
  reply_to?: string | null;
  /** Unix time in seconds to send the message at. It is sent at once when left out. */
  send_at?: number | null;
  /** Phone number with country code, a username such as `@demo`, or the address of a group or channel. */
  to: Destination;
  type: "voice";
  /** Show "typing" for this many seconds first, or "recording" before a voice note. At most 60. */
  typing_seconds?: number | null;
  view_once?: boolean;
  /** Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk. */
  wait_seconds?: number;
} | {
  /** Send it at once, also outside the sending hours of this device. For a login code, for example. */
  any_hour?: boolean;
  /** A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone. */
  by_person?: boolean;
  /** The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay. */
  disappearing_seconds?: number | null;
  file: Media;
  /** Show the message as forwarded. */
  forwarded?: boolean;
  /** Your own id for this message, made with `messages.new_id`. One is made up when you leave it out. */
  id?: string | null;
  /** This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`. */
  important?: boolean;
  /** Mention everyone in the group without listing them. */
  mention_all?: boolean;
  /** People to mention. Write `@` and their number in the text where the name should appear. */
  mentions?: Array<Address>;
  /** Your own data about this message. It comes back with the message and in its webhooks. */
  metadata?: unknown;
  /** The id of the message this one answers. */
  reply_to?: string | null;
  /** Unix time in seconds to send the message at. It is sent at once when left out. */
  send_at?: number | null;
  /** Phone number with country code, a username such as `@demo`, or the address of a group or channel. */
  to: Destination;
  type: "audio";
  /** Show "typing" for this many seconds first, or "recording" before a voice note. At most 60. */
  typing_seconds?: number | null;
  /** Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk. */
  wait_seconds?: number;
} | {
  /** Send it at once, also outside the sending hours of this device. For a login code, for example. */
  any_hour?: boolean;
  /** A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone. */
  by_person?: boolean;
  caption?: string | null;
  /** The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay. */
  disappearing_seconds?: number | null;
  file: Media;
  /** Show the message as forwarded. */
  forwarded?: boolean;
  /** Your own id for this message, made with `messages.new_id`. One is made up when you leave it out. */
  id?: string | null;
  /** This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`. */
  important?: boolean;
  /** Mention everyone in the group without listing them. */
  mention_all?: boolean;
  /** People to mention. Write `@` and their number in the text where the name should appear. */
  mentions?: Array<Address>;
  /** Your own data about this message. It comes back with the message and in its webhooks. */
  metadata?: unknown;
  /** The id of the message this one answers. */
  reply_to?: string | null;
  /** Unix time in seconds to send the message at. It is sent at once when left out. */
  send_at?: number | null;
  /** Phone number with country code, a username such as `@demo`, or the address of a group or channel. */
  to: Destination;
  type: "document";
  /** Show "typing" for this many seconds first, or "recording" before a voice note. At most 60. */
  typing_seconds?: number | null;
  /** Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk. */
  wait_seconds?: number;
} | {
  /** Send it at once, also outside the sending hours of this device. For a login code, for example. */
  any_hour?: boolean;
  /** A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone. */
  by_person?: boolean;
  /** The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay. */
  disappearing_seconds?: number | null;
  file: Media;
  /** Show the message as forwarded. */
  forwarded?: boolean;
  /** Your own id for this message, made with `messages.new_id`. One is made up when you leave it out. */
  id?: string | null;
  /** This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`. */
  important?: boolean;
  /** Mention everyone in the group without listing them. */
  mention_all?: boolean;
  /** People to mention. Write `@` and their number in the text where the name should appear. */
  mentions?: Array<Address>;
  /** Your own data about this message. It comes back with the message and in its webhooks. */
  metadata?: unknown;
  /** The id of the message this one answers. */
  reply_to?: string | null;
  /** Unix time in seconds to send the message at. It is sent at once when left out. */
  send_at?: number | null;
  /** Phone number with country code, a username such as `@demo`, or the address of a group or channel. */
  to: Destination;
  type: "sticker";
  /** Show "typing" for this many seconds first, or "recording" before a voice note. At most 60. */
  typing_seconds?: number | null;
  /** Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk. */
  wait_seconds?: number;
} | {
  address?: string | null;
  /** Send it at once, also outside the sending hours of this device. For a login code, for example. */
  any_hour?: boolean;
  /** A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone. */
  by_person?: boolean;
  /** The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay. */
  disappearing_seconds?: number | null;
  /** Show the message as forwarded. */
  forwarded?: boolean;
  /** Your own id for this message, made with `messages.new_id`. One is made up when you leave it out. */
  id?: string | null;
  /** This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`. */
  important?: boolean;
  latitude: number;
  longitude: number;
  /** Mention everyone in the group without listing them. */
  mention_all?: boolean;
  /** People to mention. Write `@` and their number in the text where the name should appear. */
  mentions?: Array<Address>;
  /** Your own data about this message. It comes back with the message and in its webhooks. */
  metadata?: unknown;
  name?: string | null;
  /** Shown on the message in place of the map. */
  picture?: Media | null;
  /** The id of the message this one answers. */
  reply_to?: string | null;
  /** Unix time in seconds to send the message at. It is sent at once when left out. */
  send_at?: number | null;
  /** Phone number with country code, a username such as `@demo`, or the address of a group or channel. */
  to: Destination;
  type: "location";
  /** Show "typing" for this many seconds first, or "recording" before a voice note. At most 60. */
  typing_seconds?: number | null;
  url?: string | null;
  /** Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk. */
  wait_seconds?: number;
} | {
  accuracy_meters?: number | null;
  /** Send it at once, also outside the sending hours of this device. For a login code, for example. */
  any_hour?: boolean;
  /** A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone. */
  by_person?: boolean;
  caption?: string | null;
  /** The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay. */
  disappearing_seconds?: number | null;
  /** Show the message as forwarded. */
  forwarded?: boolean;
  /** Direction in degrees from north. */
  heading?: number | null;
  /** Your own id for this message, made with `messages.new_id`. One is made up when you leave it out. */
  id?: string | null;
  /** This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`. */
  important?: boolean;
  latitude: number;
  longitude: number;
  /** Mention everyone in the group without listing them. */
  mention_all?: boolean;
  /** People to mention. Write `@` and their number in the text where the name should appear. */
  mentions?: Array<Address>;
  /** Your own data about this message. It comes back with the message and in its webhooks. */
  metadata?: unknown;
  /** Shown on the message in place of the map. */
  picture?: Media | null;
  /** The id of the message this one answers. */
  reply_to?: string | null;
  /** Unix time in seconds to send the message at. It is sent at once when left out. */
  send_at?: number | null;
  /** Counts up with every update of the same live location. */
  sequence?: number;
  /** Meters per second. */
  speed?: number | null;
  /** Phone number with country code, a username such as `@demo`, or the address of a group or channel. */
  to: Destination;
  type: "live_location";
  /** Show "typing" for this many seconds first, or "recording" before a voice note. At most 60. */
  typing_seconds?: number | null;
  /** Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk. */
  wait_seconds?: number;
} | {
  /** Send it at once, also outside the sending hours of this device. For a login code, for example. */
  any_hour?: boolean;
  /** A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone. */
  by_person?: boolean;
  contacts: Array<ContactCard>;
  /** The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay. */
  disappearing_seconds?: number | null;
  /** Show the message as forwarded. */
  forwarded?: boolean;
  /** Your own id for this message, made with `messages.new_id`. One is made up when you leave it out. */
  id?: string | null;
  /** This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`. */
  important?: boolean;
  /** Mention everyone in the group without listing them. */
  mention_all?: boolean;
  /** People to mention. Write `@` and their number in the text where the name should appear. */
  mentions?: Array<Address>;
  /** Your own data about this message. It comes back with the message and in its webhooks. */
  metadata?: unknown;
  /** The id of the message this one answers. */
  reply_to?: string | null;
  /** Unix time in seconds to send the message at. It is sent at once when left out. */
  send_at?: number | null;
  /** Phone number with country code, a username such as `@demo`, or the address of a group or channel. */
  to: Destination;
  type: "contacts";
  /** Show "typing" for this many seconds first, or "recording" before a voice note. At most 60. */
  typing_seconds?: number | null;
  /** Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk. */
  wait_seconds?: number;
} | {
  /** Send it at once, also outside the sending hours of this device. For a login code, for example. */
  any_hour?: boolean;
  /** A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone. */
  by_person?: boolean;
  /** How many answers one person may pick. One when left out. */
  choices?: number;
  /** The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay. */
  disappearing_seconds?: number | null;
  /** When the voting ends, in seconds since 1970. A vote after it does not count. */
  ends_at?: number | null;
  /** Show the message as forwarded. */
  forwarded?: boolean;
  /** The people in the chat do not see who voted for what. You still do. */
  hidden_voters?: boolean;
  /** Your own id for this message, made with `messages.new_id`. One is made up when you leave it out. */
  id?: string | null;
  /** This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`. */
  important?: boolean;
  /** Mention everyone in the group without listing them. */
  mention_all?: boolean;
  /** People to mention. Write `@` and their number in the text where the name should appear. */
  mentions?: Array<Address>;
  /** Your own data about this message. It comes back with the message and in its webhooks. */
  metadata?: unknown;
  /** 2 to 12 answers. */
  options: Array<string>;
  question: string;
  /** The id of the message this one answers. */
  reply_to?: string | null;
  /** Unix time in seconds to send the message at. It is sent at once when left out. */
  send_at?: number | null;
  /** Phone number with country code, a username such as `@demo`, or the address of a group or channel. */
  to: Destination;
  type: "poll";
  /** Show "typing" for this many seconds first, or "recording" before a voice note. At most 60. */
  typing_seconds?: number | null;
  /** Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk. */
  wait_seconds?: number;
} | {
  /** Send it at once, also outside the sending hours of this device. For a login code, for example. */
  any_hour?: boolean;
  /** A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone. */
  by_person?: boolean;
  /** The right answer, written exactly like in `options`. */
  correct: string;
  /** The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay. */
  disappearing_seconds?: number | null;
  /** Show the message as forwarded. */
  forwarded?: boolean;
  /** Your own id for this message, made with `messages.new_id`. One is made up when you leave it out. */
  id?: string | null;
  /** This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`. */
  important?: boolean;
  /** Mention everyone in the group without listing them. */
  mention_all?: boolean;
  /** People to mention. Write `@` and their number in the text where the name should appear. */
  mentions?: Array<Address>;
  /** Your own data about this message. It comes back with the message and in its webhooks. */
  metadata?: unknown;
  options: Array<string>;
  question: string;
  /** The id of the message this one answers. */
  reply_to?: string | null;
  /** Unix time in seconds to send the message at. It is sent at once when left out. */
  send_at?: number | null;
  /** Phone number with country code, a username such as `@demo`, or the address of a group or channel. */
  to: Destination;
  type: "quiz";
  /** Show "typing" for this many seconds first, or "recording" before a voice note. At most 60. */
  typing_seconds?: number | null;
  /** Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk. */
  wait_seconds?: number;
} | {
  /** Send it at once, also outside the sending hours of this device. For a login code, for example. */
  any_hour?: boolean;
  /** A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone. */
  by_person?: boolean;
  /** Set when it was called off, which `messages.call_off` does. */
  canceled?: boolean;
  description?: string | null;
  /** The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay. */
  disappearing_seconds?: number | null;
  ends_at?: number | null;
  /** Let people bring guests. */
  extra_guests?: boolean;
  /** Show the message as forwarded. */
  forwarded?: boolean;
  /** Your own id for this message, made with `messages.new_id`. One is made up when you leave it out. */
  id?: string | null;
  /** This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`. */
  important?: boolean;
  join_link?: string | null;
  /** Mention everyone in the group without listing them. */
  mention_all?: boolean;
  /** People to mention. Write `@` and their number in the text where the name should appear. */
  mentions?: Array<Address>;
  /** Your own data about this message. It comes back with the message and in its webhooks. */
  metadata?: unknown;
  name: string;
  place?: Place | null;
  /** The id of the message this one answers. */
  reply_to?: string | null;
  /** Unix time in seconds to send the message at. It is sent at once when left out. */
  send_at?: number | null;
  /** Unix time in seconds. */
  starts_at: number;
  /** Phone number with country code, a username such as `@demo`, or the address of a group or channel. */
  to: Destination;
  type: "event";
  /** Show "typing" for this many seconds first, or "recording" before a voice note. At most 60. */
  typing_seconds?: number | null;
  /** Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk. */
  wait_seconds?: number;
} | {
  /** Send it at once, also outside the sending hours of this device. For a login code, for example. */
  any_hour?: boolean;
  /** The text on the button that opens the list. */
  button: string;
  /** A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone. */
  by_person?: boolean;
  /** The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay. */
  disappearing_seconds?: number | null;
  footer?: string | null;
  /** Show the message as forwarded. */
  forwarded?: boolean;
  /** Your own id for this message, made with `messages.new_id`. One is made up when you leave it out. */
  id?: string | null;
  /** This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`. */
  important?: boolean;
  /** Mention everyone in the group without listing them. */
  mention_all?: boolean;
  /** People to mention. Write `@` and their number in the text where the name should appear. */
  mentions?: Array<Address>;
  /** Your own data about this message. It comes back with the message and in its webhooks. */
  metadata?: unknown;
  /** The id of the message this one answers. */
  reply_to?: string | null;
  sections: Array<ListSection>;
  /** Unix time in seconds to send the message at. It is sent at once when left out. */
  send_at?: number | null;
  text: string;
  title?: string | null;
  /** Phone number with country code, a username such as `@demo`, or the address of a group or channel. */
  to: Destination;
  type: "list";
  /** Show "typing" for this many seconds first, or "recording" before a voice note. At most 60. */
  typing_seconds?: number | null;
  /** Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk. */
  wait_seconds?: number;
} | {
  /** Send it at once, also outside the sending hours of this device. For a login code, for example. */
  any_hour?: boolean;
  buttons: Array<Button>;
  /** A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone. */
  by_person?: boolean;
  /** The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay. */
  disappearing_seconds?: number | null;
  file?: Media | null;
  footer?: string | null;
  /** Show the message as forwarded. */
  forwarded?: boolean;
  /** Your own id for this message, made with `messages.new_id`. One is made up when you leave it out. */
  id?: string | null;
  /** This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`. */
  important?: boolean;
  /** Mention everyone in the group without listing them. */
  mention_all?: boolean;
  /** People to mention. Write `@` and their number in the text where the name should appear. */
  mentions?: Array<Address>;
  /** Your own data about this message. It comes back with the message and in its webhooks. */
  metadata?: unknown;
  /** The id of the message this one answers. */
  reply_to?: string | null;
  /** Unix time in seconds to send the message at. It is sent at once when left out. */
  send_at?: number | null;
  text: string;
  title?: string | null;
  /** Phone number with country code, a username such as `@demo`, or the address of a group or channel. */
  to: Destination;
  type: "buttons";
  /** Show "typing" for this many seconds first, or "recording" before a voice note. At most 60. */
  typing_seconds?: number | null;
  /** Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk. */
  wait_seconds?: number;
} | {
  /** Send it at once, also outside the sending hours of this device. For a login code, for example. */
  any_hour?: boolean;
  /** A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone. */
  by_person?: boolean;
  /** 2 to 10 cards. */
  cards: Array<Card>;
  /** The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay. */
  disappearing_seconds?: number | null;
  footer?: string | null;
  /** Show the message as forwarded. */
  forwarded?: boolean;
  /** Your own id for this message, made with `messages.new_id`. One is made up when you leave it out. */
  id?: string | null;
  /** This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`. */
  important?: boolean;
  /** Mention everyone in the group without listing them. */
  mention_all?: boolean;
  /** People to mention. Write `@` and their number in the text where the name should appear. */
  mentions?: Array<Address>;
  /** Your own data about this message. It comes back with the message and in its webhooks. */
  metadata?: unknown;
  /** The id of the message this one answers. */
  reply_to?: string | null;
  /** Unix time in seconds to send the message at. It is sent at once when left out. */
  send_at?: number | null;
  text: string;
  /** Phone number with country code, a username such as `@demo`, or the address of a group or channel. */
  to: Destination;
  type: "carousel";
  /** Show "typing" for this many seconds first, or "recording" before a voice note. At most 60. */
  typing_seconds?: number | null;
  /** Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk. */
  wait_seconds?: number;
} | {
  /** Send it at once, also outside the sending hours of this device. For a login code, for example. */
  any_hour?: boolean;
  /** A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone. */
  by_person?: boolean;
  /** Three letters, such as `USD`. */
  currency?: string | null;
  description?: string | null;
  /** The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay. */
  disappearing_seconds?: number | null;
  file?: Media | null;
  footer?: string | null;
  /** Show the message as forwarded. */
  forwarded?: boolean;
  /** Your own id for this message, made with `messages.new_id`. One is made up when you leave it out. */
  id?: string | null;
  /** This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`. */
  important?: boolean;
  /** Mention everyone in the group without listing them. */
  mention_all?: boolean;
  /** People to mention. Write `@` and their number in the text where the name should appear. */
  mentions?: Array<Address>;
  /** Your own data about this message. It comes back with the message and in its webhooks. */
  metadata?: unknown;
  /** The business that owns the catalog. */
  owner: Address;
  price?: number | null;
  product_id: string;
  /** The id of the message this one answers. */
  reply_to?: string | null;
  /** Lower than the price, which is then shown crossed out. */
  sale_price?: number | null;
  /** Unix time in seconds to send the message at. It is sent at once when left out. */
  send_at?: number | null;
  text?: string | null;
  title: string;
  /** Phone number with country code, a username such as `@demo`, or the address of a group or channel. */
  to: Destination;
  type: "product";
  /** Show "typing" for this many seconds first, or "recording" before a voice note. At most 60. */
  typing_seconds?: number | null;
  url?: string | null;
  /** Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk. */
  wait_seconds?: number;
} | {
  /** Send it at once, also outside the sending hours of this device. For a login code, for example. */
  any_hour?: boolean;
  /** The text on the button that opens the list. */
  button: string;
  /** A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone. */
  by_person?: boolean;
  /** The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay. */
  disappearing_seconds?: number | null;
  footer?: string | null;
  /** Show the message as forwarded. */
  forwarded?: boolean;
  /** Your own id for this message, made with `messages.new_id`. One is made up when you leave it out. */
  id?: string | null;
  /** This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`. */
  important?: boolean;
  /** Mention everyone in the group without listing them. */
  mention_all?: boolean;
  /** People to mention. Write `@` and their number in the text where the name should appear. */
  mentions?: Array<Address>;
  /** Your own data about this message. It comes back with the message and in its webhooks. */
  metadata?: unknown;
  /** The business that owns the catalog. */
  owner: Address;
  /** The id of the message this one answers. */
  reply_to?: string | null;
  /** At most 30 products in all. The picture of the first one is on the message. */
  sections: Array<ProductGroup>;
  /** Unix time in seconds to send the message at. It is sent at once when left out. */
  send_at?: number | null;
  text: string;
  title?: string | null;
  /** Phone number with country code, a username such as `@demo`, or the address of a group or channel. */
  to: Destination;
  type: "products";
  /** Show "typing" for this many seconds first, or "recording" before a voice note. At most 60. */
  typing_seconds?: number | null;
  /** Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk. */
  wait_seconds?: number;
} | {
  /** Send it at once, also outside the sending hours of this device. For a login code, for example. */
  any_hour?: boolean;
  /** A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone. */
  by_person?: boolean;
  description?: string | null;
  /** The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay. */
  disappearing_seconds?: number | null;
  file?: Media | null;
  footer?: string | null;
  /** Show the message as forwarded. */
  forwarded?: boolean;
  /** Your own id for this message, made with `messages.new_id`. One is made up when you leave it out. */
  id?: string | null;
  /** This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`. */
  important?: boolean;
  /** Mention everyone in the group without listing them. */
  mention_all?: boolean;
  /** People to mention. Write `@` and their number in the text where the name should appear. */
  mentions?: Array<Address>;
  /** Your own data about this message. It comes back with the message and in its webhooks. */
  metadata?: unknown;
  /** The business that owns the catalog. */
  owner: Address;
  /** The id of the message this one answers. */
  reply_to?: string | null;
  /** Unix time in seconds to send the message at. It is sent at once when left out. */
  send_at?: number | null;
  text?: string | null;
  title: string;
  /** Phone number with country code, a username such as `@demo`, or the address of a group or channel. */
  to: Destination;
  type: "catalog";
  /** Show "typing" for this many seconds first, or "recording" before a voice note. At most 60. */
  typing_seconds?: number | null;
  /** Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk. */
  wait_seconds?: number;
} | {
  /** Send it at once, also outside the sending hours of this device. For a login code, for example. */
  any_hour?: boolean;
  /** A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone. */
  by_person?: boolean;
  currency?: string | null;
  /** The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay. */
  disappearing_seconds?: number | null;
  /** Show the message as forwarded. */
  forwarded?: boolean;
  /** Your own id for this message, made with `messages.new_id`. One is made up when you leave it out. */
  id?: string | null;
  /** This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`. */
  important?: boolean;
  /** How many products. */
  items?: number | null;
  /** Mention everyone in the group without listing them. */
  mention_all?: boolean;
  /** People to mention. Write `@` and their number in the text where the name should appear. */
  mentions?: Array<Address>;
  /** Your own data about this message. It comes back with the message and in its webhooks. */
  metadata?: unknown;
  /** The id of the order. */
  order: string;
  /** The id of the message this one answers. */
  reply_to?: string | null;
  /** The business that sells them. */
  seller?: string | null;
  /** Unix time in seconds to send the message at. It is sent at once when left out. */
  send_at?: number | null;
  text?: string | null;
  title?: string | null;
  /** Phone number with country code, a username such as `@demo`, or the address of a group or channel. */
  to: Destination;
  /** Opens the order. WhatsApp makes it together with the id. */
  token: string;
  /** The total times 1000. */
  total_1000?: number | null;
  type: "order";
  /** Show "typing" for this many seconds first, or "recording" before a voice note. At most 60. */
  typing_seconds?: number | null;
  /** Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk. */
  wait_seconds?: number;
} | {
  /** Send it at once, also outside the sending hours of this device. For a login code, for example. */
  any_hour?: boolean;
  bill: Bill;
  /** A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone. */
  by_person?: boolean;
  /** The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay. */
  disappearing_seconds?: number | null;
  /** An image above it. */
  file?: Media | null;
  footer?: string | null;
  /** Show the message as forwarded. */
  forwarded?: boolean;
  /** Your own id for this message, made with `messages.new_id`. One is made up when you leave it out. */
  id?: string | null;
  /** This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`. */
  important?: boolean;
  /** Mention everyone in the group without listing them. */
  mention_all?: boolean;
  /** People to mention. Write `@` and their number in the text where the name should appear. */
  mentions?: Array<Address>;
  /** Your own data about this message. It comes back with the message and in its webhooks. */
  metadata?: unknown;
  /** The id of the message this one answers. */
  reply_to?: string | null;
  /** Unix time in seconds to send the message at. It is sent at once when left out. */
  send_at?: number | null;
  text: string;
  /** Phone number with country code, a username such as `@demo`, or the address of a group or channel. */
  to: Destination;
  type: "bill";
  /** Show "typing" for this many seconds first, or "recording" before a voice note. At most 60. */
  typing_seconds?: number | null;
  /** Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk. */
  wait_seconds?: number;
} | {
  /** Send it at once, also outside the sending hours of this device. For a login code, for example. */
  any_hour?: boolean;
  /** A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone. */
  by_person?: boolean;
  /** The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay. */
  disappearing_seconds?: number | null;
  footer?: string | null;
  /** Show the message as forwarded. */
  forwarded?: boolean;
  /** Your own id for this message, made with `messages.new_id`. One is made up when you leave it out. */
  id?: string | null;
  /** This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`. */
  important?: boolean;
  /** Mention everyone in the group without listing them. */
  mention_all?: boolean;
  /** People to mention. Write `@` and their number in the text where the name should appear. */
  mentions?: Array<Address>;
  /** Your own data about this message. It comes back with the message and in its webhooks. */
  metadata?: unknown;
  /** Why, such as the reason it was cancelled. */
  note?: string | null;
  /** The `reference` of the bill. */
  reference: string;
  /** The id of the message this one answers. */
  reply_to?: string | null;
  /** Unix time in seconds to send the message at. It is sent at once when left out. */
  send_at?: number | null;
  status: OrderStep;
  text: string;
  /** Phone number with country code, a username such as `@demo`, or the address of a group or channel. */
  to: Destination;
  type: "order_status";
  /** Show "typing" for this many seconds first, or "recording" before a voice note. At most 60. */
  typing_seconds?: number | null;
  /** Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk. */
  wait_seconds?: number;
} | {
  /** Send it at once, also outside the sending hours of this device. For a login code, for example. */
  any_hour?: boolean;
  /** A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone. */
  by_person?: boolean;
  /** The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay. */
  disappearing_seconds?: number | null;
  file: Media;
  /** Show the message as forwarded. */
  forwarded?: boolean;
  /** Your own id for this message, made with `messages.new_id`. One is made up when you leave it out. */
  id?: string | null;
  /** This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`. */
  important?: boolean;
  /** Mention everyone in the group without listing them. */
  mention_all?: boolean;
  /** People to mention. Write `@` and their number in the text where the name should appear. */
  mentions?: Array<Address>;
  /** Your own data about this message. It comes back with the message and in its webhooks. */
  metadata?: unknown;
  note?: string | null;
  /** The id of the message this one answers. */
  reply_to?: string | null;
  /** Unix time in seconds to send the message at. It is sent at once when left out. */
  send_at?: number | null;
  /** Phone number with country code, a username such as `@demo`, or the address of a group or channel. */
  to: Destination;
  /** Your own number of the invoice. */
  token?: string | null;
  type: "invoice";
  /** Show "typing" for this many seconds first, or "recording" before a voice note. At most 60. */
  typing_seconds?: number | null;
  /** Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk. */
  wait_seconds?: number;
} | {
  amount: number;
  /** Send it at once, also outside the sending hours of this device. For a login code, for example. */
  any_hour?: boolean;
  /** A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone. */
  by_person?: boolean;
  /** Three letters, such as `INR`. */
  currency: string;
  /** The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay. */
  disappearing_seconds?: number | null;
  /** Unix time in seconds. */
  expires_at?: number | null;
  /** Show the message as forwarded. */
  forwarded?: boolean;
  /** Your own id for this message, made with `messages.new_id`. One is made up when you leave it out. */
  id?: string | null;
  /** This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`. */
  important?: boolean;
  /** Mention everyone in the group without listing them. */
  mention_all?: boolean;
  /** People to mention. Write `@` and their number in the text where the name should appear. */
  mentions?: Array<Address>;
  /** Your own data about this message. It comes back with the message and in its webhooks. */
  metadata?: unknown;
  note?: string | null;
  /** The id of the message this one answers. */
  reply_to?: string | null;
  /** Unix time in seconds to send the message at. It is sent at once when left out. */
  send_at?: number | null;
  /** Phone number with country code, a username such as `@demo`, or the address of a group or channel. */
  to: Destination;
  type: "payment_request";
  /** Show "typing" for this many seconds first, or "recording" before a voice note. At most 60. */
  typing_seconds?: number | null;
  /** Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk. */
  wait_seconds?: number;
} | {
  /** Send it at once, also outside the sending hours of this device. For a login code, for example. */
  any_hour?: boolean;
  /** A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone. */
  by_person?: boolean;
  /** Set when it was called off, which `messages.call_off` does. */
  canceled?: boolean;
  /** The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay. */
  disappearing_seconds?: number | null;
  /** Show the message as forwarded. */
  forwarded?: boolean;
  /** Your own id for this message, made with `messages.new_id`. One is made up when you leave it out. */
  id?: string | null;
  /** This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`. */
  important?: boolean;
  /** Mention everyone in the group without listing them. */
  mention_all?: boolean;
  /** People to mention. Write `@` and their number in the text where the name should appear. */
  mentions?: Array<Address>;
  /** Your own data about this message. It comes back with the message and in its webhooks. */
  metadata?: unknown;
  /** The id of the message this one answers. */
  reply_to?: string | null;
  /** Unix time in seconds to send the message at. It is sent at once when left out. */
  send_at?: number | null;
  /** Unix time in seconds. */
  starts_at: number;
  title: string;
  /** Phone number with country code, a username such as `@demo`, or the address of a group or channel. */
  to: Destination;
  type: "scheduled_call";
  /** Show "typing" for this many seconds first, or "recording" before a voice note. At most 60. */
  typing_seconds?: number | null;
  video?: boolean;
  /** Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk. */
  wait_seconds?: number;
} | {
  /** Send it at once, also outside the sending hours of this device. For a login code, for example. */
  any_hour?: boolean;
  /** A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone. */
  by_person?: boolean;
  caption?: string | null;
  channel: Address;
  /** The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay. */
  disappearing_seconds?: number | null;
  /** Show the message as forwarded. */
  forwarded?: boolean;
  /** Your own id for this message, made with `messages.new_id`. One is made up when you leave it out. */
  id?: string | null;
  /** This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`. */
  important?: boolean;
  /** Mention everyone in the group without listing them. */
  mention_all?: boolean;
  /** People to mention. Write `@` and their number in the text where the name should appear. */
  mentions?: Array<Address>;
  /** Your own data about this message. It comes back with the message and in its webhooks. */
  metadata?: unknown;
  name: string;
  /** The picture on the card. */
  picture?: Media | null;
  /** The id of the message this one answers. */
  reply_to?: string | null;
  /** Unix time in seconds to send the message at. It is sent at once when left out. */
  send_at?: number | null;
  /** Phone number with country code, a username such as `@demo`, or the address of a group or channel. */
  to: Destination;
  type: "channel_invite";
  /** Show "typing" for this many seconds first, or "recording" before a voice note. At most 60. */
  typing_seconds?: number | null;
  /** Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk. */
  wait_seconds?: number;
} | {
  /** Send it at once, also outside the sending hours of this device. For a login code, for example. */
  any_hour?: boolean;
  /** A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone. */
  by_person?: boolean;
  /** The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay. */
  disappearing_seconds?: number | null;
  /** Show the message as forwarded. */
  forwarded?: boolean;
  /** Your own id for this message, made with `messages.new_id`. One is made up when you leave it out. */
  id?: string | null;
  /** This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`. */
  important?: boolean;
  /** Mention everyone in the group without listing them. */
  mention_all?: boolean;
  /** People to mention. Write `@` and their number in the text where the name should appear. */
  mentions?: Array<Address>;
  /** Such as `{"extendedTextMessage": {"text": "Hello"}}`. Bytes are base64. It goes out as it is, without mentions or an answer added. */
  message: unknown;
  /** Your own data about this message. It comes back with the message and in its webhooks. */
  metadata?: unknown;
  /** The id of the message this one answers. */
  reply_to?: string | null;
  /** Unix time in seconds to send the message at. It is sent at once when left out. */
  send_at?: number | null;
  /** Phone number with country code, a username such as `@demo`, or the address of a group or channel. */
  to: Destination;
  type: "raw";
  /** Show "typing" for this many seconds first, or "recording" before a voice note. At most 60. */
  typing_seconds?: number | null;
  /** Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk. */
  wait_seconds?: number;
} | {
  /** Send it at once, also outside the sending hours of this device. For a login code, for example. */
  any_hour?: boolean;
  /** A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone. */
  by_person?: boolean;
  caption?: string | null;
  /** The code at the end of the invite link, or the one a group operation returned for this person. */
  code: string;
  /** The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay. */
  disappearing_seconds?: number | null;
  expires_at?: number | null;
  /** Show the message as forwarded. */
  forwarded?: boolean;
  group: Address;
  /** Your own id for this message, made with `messages.new_id`. One is made up when you leave it out. */
  id?: string | null;
  /** This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`. */
  important?: boolean;
  /** Mention everyone in the group without listing them. */
  mention_all?: boolean;
  /** People to mention. Write `@` and their number in the text where the name should appear. */
  mentions?: Array<Address>;
  /** Your own data about this message. It comes back with the message and in its webhooks. */
  metadata?: unknown;
  name: string;
  /** The id of the message this one answers. */
  reply_to?: string | null;
  /** Unix time in seconds to send the message at. It is sent at once when left out. */
  send_at?: number | null;
  /** Phone number with country code, a username such as `@demo`, or the address of a group or channel. */
  to: Destination;
  type: "group_invite";
  /** Show "typing" for this many seconds first, or "recording" before a voice note. At most 60. */
  typing_seconds?: number | null;
  /** Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk. */
  wait_seconds?: number;
} | {
  /** Send it at once, also outside the sending hours of this device. For a login code, for example. */
  any_hour?: boolean;
  /** A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone. */
  by_person?: boolean;
  caption?: string | null;
  channel: Address;
  /** The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay. */
  disappearing_seconds?: number | null;
  expires_at?: number | null;
  /** Show the message as forwarded. */
  forwarded?: boolean;
  /** Your own id for this message, made with `messages.new_id`. One is made up when you leave it out. */
  id?: string | null;
  /** This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`. */
  important?: boolean;
  /** Mention everyone in the group without listing them. */
  mention_all?: boolean;
  /** People to mention. Write `@` and their number in the text where the name should appear. */
  mentions?: Array<Address>;
  /** Your own data about this message. It comes back with the message and in its webhooks. */
  metadata?: unknown;
  name: string;
  /** The id of the message this one answers. */
  reply_to?: string | null;
  /** Unix time in seconds to send the message at. It is sent at once when left out. */
  send_at?: number | null;
  /** Phone number with country code, a username such as `@demo`, or the address of a group or channel. */
  to: Destination;
  type: "channel_admin_invite";
  /** Show "typing" for this many seconds first, or "recording" before a voice note. At most 60. */
  typing_seconds?: number | null;
  /** Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk. */
  wait_seconds?: number;
} | {
  /** Send it at once, also outside the sending hours of this device. For a login code, for example. */
  any_hour?: boolean;
  /** A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone. */
  by_person?: boolean;
  /** The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay. */
  disappearing_seconds?: number | null;
  /** Show the message as forwarded. */
  forwarded?: boolean;
  /** Your own id for this message, made with `messages.new_id`. One is made up when you leave it out. */
  id?: string | null;
  /** This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`. */
  important?: boolean;
  /** 2 to 30 images or videos. */
  items: Array<AlbumItem>;
  /** Mention everyone in the group without listing them. */
  mention_all?: boolean;
  /** People to mention. Write `@` and their number in the text where the name should appear. */
  mentions?: Array<Address>;
  /** Your own data about this message. It comes back with the message and in its webhooks. */
  metadata?: unknown;
  /** The id of the message this one answers. */
  reply_to?: string | null;
  /** Unix time in seconds to send the message at. It is sent at once when left out. */
  send_at?: number | null;
  /** Phone number with country code, a username such as `@demo`, or the address of a group or channel. */
  to: Destination;
  type: "album";
  /** Show "typing" for this many seconds first, or "recording" before a voice note. At most 60. */
  typing_seconds?: number | null;
  /** Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk. */
  wait_seconds?: number;
} | {
  /** Send it at once, also outside the sending hours of this device. For a login code, for example. */
  any_hour?: boolean;
  /** A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone. */
  by_person?: boolean;
  /** The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay. */
  disappearing_seconds?: number | null;
  /** Show the message as forwarded. */
  forwarded?: boolean;
  /** Your own id for this message, made with `messages.new_id`. One is made up when you leave it out. */
  id?: string | null;
  /** This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`. */
  important?: boolean;
  /** Mention everyone in the group without listing them. */
  mention_all?: boolean;
  /** People to mention. Write `@` and their number in the text where the name should appear. */
  mentions?: Array<Address>;
  /** Your own data about this message. It comes back with the message and in its webhooks. */
  metadata?: unknown;
  /** The id of the message this one answers. */
  reply_to?: string | null;
  /** Unix time in seconds to send the message at. It is sent at once when left out. */
  send_at?: number | null;
  /** Phone number with country code, a username such as `@demo`, or the address of a group or channel. */
  to: Destination;
  type: "phone_request";
  /** Show "typing" for this many seconds first, or "recording" before a voice note. At most 60. */
  typing_seconds?: number | null;
  /** Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk. */
  wait_seconds?: number;
} | {
  /** Send it at once, also outside the sending hours of this device. For a login code, for example. */
  any_hour?: boolean;
  /** A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone. */
  by_person?: boolean;
  /** The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay. */
  disappearing_seconds?: number | null;
  footer?: string | null;
  /** Show the message as forwarded. */
  forwarded?: boolean;
  /** Your own id for this message, made with `messages.new_id`. One is made up when you leave it out. */
  id?: string | null;
  /** This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`. */
  important?: boolean;
  /** Mention everyone in the group without listing them. */
  mention_all?: boolean;
  /** People to mention. Write `@` and their number in the text where the name should appear. */
  mentions?: Array<Address>;
  /** Your own data about this message. It comes back with the message and in its webhooks. */
  metadata?: unknown;
  /** The id of the message this one answers. */
  reply_to?: string | null;
  /** Unix time in seconds to send the message at. It is sent at once when left out. */
  send_at?: number | null;
  text: string;
  /** Phone number with country code, a username such as `@demo`, or the address of a group or channel. */
  to: Destination;
  type: "location_request";
  /** Show "typing" for this many seconds first, or "recording" before a voice note. At most 60. */
  typing_seconds?: number | null;
  /** Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk. */
  wait_seconds?: number;
} | {
  /** Send it at once, also outside the sending hours of this device. For a login code, for example. */
  any_hour?: boolean;
  /** A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone. */
  by_person?: boolean;
  /** What fills the blanks, in Meta's own form: `[{"type": "body", "parameters": [{"type": "text", "text": "Ben"}]}]`. */
  components?: Array<unknown>;
  /** The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay. */
  disappearing_seconds?: number | null;
  /** Show the message as forwarded. */
  forwarded?: boolean;
  /** Your own id for this message, made with `messages.new_id`. One is made up when you leave it out. */
  id?: string | null;
  /** This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`. */
  important?: boolean;
  /** The language of the template as Meta writes it, such as `id` or `en_US`. */
  language: string;
  /** Mention everyone in the group without listing them. */
  mention_all?: boolean;
  /** People to mention. Write `@` and their number in the text where the name should appear. */
  mentions?: Array<Address>;
  /** Your own data about this message. It comes back with the message and in its webhooks. */
  metadata?: unknown;
  name: string;
  /** The id of the message this one answers. */
  reply_to?: string | null;
  /** Unix time in seconds to send the message at. It is sent at once when left out. */
  send_at?: number | null;
  /** Phone number with country code, a username such as `@demo`, or the address of a group or channel. */
  to: Destination;
  type: "template";
  /** Show "typing" for this many seconds first, or "recording" before a voice note. At most 60. */
  typing_seconds?: number | null;
  /** Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk. */
  wait_seconds?: number;
} | {
  /** Send it at once, also outside the sending hours of this device. For a login code, for example. */
  any_hour?: boolean;
  /** The text on the button that opens the form. */
  button: string;
  /** A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone. */
  by_person?: boolean;
  /** What the first screen gets to show. */
  data?: unknown;
  /** The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay. */
  disappearing_seconds?: number | null;
  /** Send a flow that is not published yet, to try it. */
  draft?: boolean;
  /** The id of the flow, or its name. */
  flow: string;
  footer?: string | null;
  /** Show the message as forwarded. */
  forwarded?: boolean;
  /** Your own id for this message, made with `messages.new_id`. One is made up when you leave it out. */
  id?: string | null;
  /** This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`. */
  important?: boolean;
  /** Mention everyone in the group without listing them. */
  mention_all?: boolean;
  /** People to mention. Write `@` and their number in the text where the name should appear. */
  mentions?: Array<Address>;
  /** Your own data about this message. It comes back with the message and in its webhooks. */
  metadata?: unknown;
  /** The id of the message this one answers. */
  reply_to?: string | null;
  /** The first screen. Without it, the endpoint of the flow is asked. */
  screen?: string | null;
  /** Unix time in seconds to send the message at. It is sent at once when left out. */
  send_at?: number | null;
  text: string;
  title?: string | null;
  /** Phone number with country code, a username such as `@demo`, or the address of a group or channel. */
  to: Destination;
  /** Your own word for this one form. It comes back with the answers. */
  token?: string | null;
  type: "flow";
  /** Show "typing" for this many seconds first, or "recording" before a voice note. At most 60. */
  typing_seconds?: number | null;
  /** Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk. */
  wait_seconds?: number;
};
/** Send an audio file. */
export type SendAudio = {
  /** Send it at once, also outside the sending hours of this device. For a login code, for example. */
  any_hour?: boolean;
  /** A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone. */
  by_person?: boolean;
  /** The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay. */
  disappearing_seconds?: number | null;
  file: Media;
  /** Show the message as forwarded. */
  forwarded?: boolean;
  /** Your own id for this message, made with `messages.new_id`. One is made up when you leave it out. */
  id?: string | null;
  /** This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`. */
  important?: boolean;
  /** Mention everyone in the group without listing them. */
  mention_all?: boolean;
  /** People to mention. Write `@` and their number in the text where the name should appear. */
  mentions?: Array<Address>;
  /** Your own data about this message. It comes back with the message and in its webhooks. */
  metadata?: unknown;
  /** The id of the message this one answers. */
  reply_to?: string | null;
  /** Unix time in seconds to send the message at. It is sent at once when left out. */
  send_at?: number | null;
  /** Phone number with country code, a username such as `@demo`, or the address of a group or channel. */
  to: Destination;
  /** Show "typing" for this many seconds first, or "recording" before a voice note. At most 60. */
  typing_seconds?: number | null;
  /** Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk. */
  wait_seconds?: number;
};
/** Send a bill with its products, the total, and how to pay it. */
export type SendBill = {
  /** Send it at once, also outside the sending hours of this device. For a login code, for example. */
  any_hour?: boolean;
  /** What is bought, what it costs and how it can be paid. */
  bill: Bill;
  /** A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone. */
  by_person?: boolean;
  /** The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay. */
  disappearing_seconds?: number | null;
  /** An image above it. */
  file?: Media | null;
  /** A small grey line at the end. */
  footer?: string | null;
  /** Show the message as forwarded. */
  forwarded?: boolean;
  /** Your own id for this message, made with `messages.new_id`. One is made up when you leave it out. */
  id?: string | null;
  /** This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`. */
  important?: boolean;
  /** Mention everyone in the group without listing them. */
  mention_all?: boolean;
  /** People to mention. Write `@` and their number in the text where the name should appear. */
  mentions?: Array<Address>;
  /** Your own data about this message. It comes back with the message and in its webhooks. */
  metadata?: unknown;
  /** The id of the message this one answers. */
  reply_to?: string | null;
  /** Unix time in seconds to send the message at. It is sent at once when left out. */
  send_at?: number | null;
  /** The words above the buttons, the cards or the list. */
  text: string;
  /** Phone number with country code, a username such as `@demo`, or the address of a group or channel. */
  to: Destination;
  /** Show "typing" for this many seconds first, or "recording" before a voice note. At most 60. */
  typing_seconds?: number | null;
  /** Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk. */
  wait_seconds?: number;
};
/** Send a text with buttons, and an image or video above it if you like. */
export type SendButtons = {
  /** Send it at once, also outside the sending hours of this device. For a login code, for example. */
  any_hour?: boolean;
  /** 1 to 10 buttons: a reply, a link, a call or a code to copy. */
  buttons: Array<Button>;
  /** A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone. */
  by_person?: boolean;
  /** The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay. */
  disappearing_seconds?: number | null;
  file?: Media | null;
  /** A small grey line at the end. */
  footer?: string | null;
  /** Show the message as forwarded. */
  forwarded?: boolean;
  /** Your own id for this message, made with `messages.new_id`. One is made up when you leave it out. */
  id?: string | null;
  /** This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`. */
  important?: boolean;
  /** Mention everyone in the group without listing them. */
  mention_all?: boolean;
  /** People to mention. Write `@` and their number in the text where the name should appear. */
  mentions?: Array<Address>;
  /** Your own data about this message. It comes back with the message and in its webhooks. */
  metadata?: unknown;
  /** The id of the message this one answers. */
  reply_to?: string | null;
  /** Unix time in seconds to send the message at. It is sent at once when left out. */
  send_at?: number | null;
  /** The words above the buttons, the cards or the list. */
  text: string;
  /** A bold line above the text. */
  title?: string | null;
  /** Phone number with country code, a username such as `@demo`, or the address of a group or channel. */
  to: Destination;
  /** Show "typing" for this many seconds first, or "recording" before a voice note. At most 60. */
  typing_seconds?: number | null;
  /** Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk. */
  wait_seconds?: number;
};
/** Send cards that people swipe through. */
export type SendCarousel = {
  /** Send it at once, also outside the sending hours of this device. For a login code, for example. */
  any_hour?: boolean;
  /** A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone. */
  by_person?: boolean;
  /** 2 to 10 cards. */
  cards: Array<Card>;
  /** The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay. */
  disappearing_seconds?: number | null;
  /** A small grey line at the end. */
  footer?: string | null;
  /** Show the message as forwarded. */
  forwarded?: boolean;
  /** Your own id for this message, made with `messages.new_id`. One is made up when you leave it out. */
  id?: string | null;
  /** This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`. */
  important?: boolean;
  /** Mention everyone in the group without listing them. */
  mention_all?: boolean;
  /** People to mention. Write `@` and their number in the text where the name should appear. */
  mentions?: Array<Address>;
  /** Your own data about this message. It comes back with the message and in its webhooks. */
  metadata?: unknown;
  /** The id of the message this one answers. */
  reply_to?: string | null;
  /** Unix time in seconds to send the message at. It is sent at once when left out. */
  send_at?: number | null;
  /** The words above the buttons, the cards or the list. */
  text: string;
  /** Phone number with country code, a username such as `@demo`, or the address of a group or channel. */
  to: Destination;
  /** Show "typing" for this many seconds first, or "recording" before a voice note. At most 60. */
  typing_seconds?: number | null;
  /** Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk. */
  wait_seconds?: number;
};
/** Send the whole catalog of a business. */
export type SendCatalog = {
  /** Send it at once, also outside the sending hours of this device. For a login code, for example. */
  any_hour?: boolean;
  /** A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone. */
  by_person?: boolean;
  /** The line under the name of the catalog. */
  description?: string | null;
  /** The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay. */
  disappearing_seconds?: number | null;
  file?: Media | null;
  /** A small grey line at the end. */
  footer?: string | null;
  /** Show the message as forwarded. */
  forwarded?: boolean;
  /** Your own id for this message, made with `messages.new_id`. One is made up when you leave it out. */
  id?: string | null;
  /** This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`. */
  important?: boolean;
  /** Mention everyone in the group without listing them. */
  mention_all?: boolean;
  /** People to mention. Write `@` and their number in the text where the name should appear. */
  mentions?: Array<Address>;
  /** Your own data about this message. It comes back with the message and in its webhooks. */
  metadata?: unknown;
  /** The business that owns the catalog. */
  owner: Address;
  /** The id of the message this one answers. */
  reply_to?: string | null;
  /** Unix time in seconds to send the message at. It is sent at once when left out. */
  send_at?: number | null;
  /** The words above the buttons, the cards or the list. */
  text?: string | null;
  /** A bold line above the text. */
  title: string;
  /** Phone number with country code, a username such as `@demo`, or the address of a group or channel. */
  to: Destination;
  /** Show "typing" for this many seconds first, or "recording" before a voice note. At most 60. */
  typing_seconds?: number | null;
  /** Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk. */
  wait_seconds?: number;
};
/** Send somebody the invitation to run a channel with you, made by `channels.invite_admin`. */
export type SendChannelAdminInvite = {
  /** Send it at once, also outside the sending hours of this device. For a login code, for example. */
  any_hour?: boolean;
  /** A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone. */
  by_person?: boolean;
  /** The words under the invitation. */
  caption?: string | null;
  channel: Address;
  /** The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay. */
  disappearing_seconds?: number | null;
  /** When the invitation ends, in Unix seconds. */
  expires_at?: number | null;
  /** Show the message as forwarded. */
  forwarded?: boolean;
  /** Your own id for this message, made with `messages.new_id`. One is made up when you leave it out. */
  id?: string | null;
  /** This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`. */
  important?: boolean;
  /** Mention everyone in the group without listing them. */
  mention_all?: boolean;
  /** People to mention. Write `@` and their number in the text where the name should appear. */
  mentions?: Array<Address>;
  /** Your own data about this message. It comes back with the message and in its webhooks. */
  metadata?: unknown;
  /** The name of the channel, shown on the invitation. */
  name: string;
  /** The id of the message this one answers. */
  reply_to?: string | null;
  /** Unix time in seconds to send the message at. It is sent at once when left out. */
  send_at?: number | null;
  /** Phone number with country code, a username such as `@demo`, or the address of a group or channel. */
  to: Destination;
  /** Show "typing" for this many seconds first, or "recording" before a voice note. At most 60. */
  typing_seconds?: number | null;
  /** Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk. */
  wait_seconds?: number;
};
/** Send a card that invites people to follow a channel. */
export type SendChannelInvite = {
  /** Send it at once, also outside the sending hours of this device. For a login code, for example. */
  any_hour?: boolean;
  /** A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone. */
  by_person?: boolean;
  /** The words under the file. The marks for bold and italic work here too. */
  caption?: string | null;
  channel: Address;
  /** The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay. */
  disappearing_seconds?: number | null;
  /** Show the message as forwarded. */
  forwarded?: boolean;
  /** Your own id for this message, made with `messages.new_id`. One is made up when you leave it out. */
  id?: string | null;
  /** This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`. */
  important?: boolean;
  /** Mention everyone in the group without listing them. */
  mention_all?: boolean;
  /** People to mention. Write `@` and their number in the text where the name should appear. */
  mentions?: Array<Address>;
  /** Your own data about this message. It comes back with the message and in its webhooks. */
  metadata?: unknown;
  /** The name of the channel, as the invitation shows it. */
  name: string;
  /** The picture on the card. */
  picture?: Media | null;
  /** The id of the message this one answers. */
  reply_to?: string | null;
  /** Unix time in seconds to send the message at. It is sent at once when left out. */
  send_at?: number | null;
  /** Phone number with country code, a username such as `@demo`, or the address of a group or channel. */
  to: Destination;
  /** Show "typing" for this many seconds first, or "recording" before a voice note. At most 60. */
  typing_seconds?: number | null;
  /** Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk. */
  wait_seconds?: number;
};
/** Send one or more contacts. */
export type SendContacts = {
  /** Send it at once, also outside the sending hours of this device. For a login code, for example. */
  any_hour?: boolean;
  /** A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone. */
  by_person?: boolean;
  /** 1 to 100 people whose cards you send. */
  contacts: Array<ContactCard>;
  /** The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay. */
  disappearing_seconds?: number | null;
  /** Show the message as forwarded. */
  forwarded?: boolean;
  /** Your own id for this message, made with `messages.new_id`. One is made up when you leave it out. */
  id?: string | null;
  /** This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`. */
  important?: boolean;
  /** Mention everyone in the group without listing them. */
  mention_all?: boolean;
  /** People to mention. Write `@` and their number in the text where the name should appear. */
  mentions?: Array<Address>;
  /** Your own data about this message. It comes back with the message and in its webhooks. */
  metadata?: unknown;
  /** The id of the message this one answers. */
  reply_to?: string | null;
  /** Unix time in seconds to send the message at. It is sent at once when left out. */
  send_at?: number | null;
  /** Phone number with country code, a username such as `@demo`, or the address of a group or channel. */
  to: Destination;
  /** Show "typing" for this many seconds first, or "recording" before a voice note. At most 60. */
  typing_seconds?: number | null;
  /** Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk. */
  wait_seconds?: number;
};
/** Send any file as a document. */
export type SendDocument = {
  /** Send it at once, also outside the sending hours of this device. For a login code, for example. */
  any_hour?: boolean;
  /** A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone. */
  by_person?: boolean;
  /** The words under the file. The marks for bold and italic work here too. */
  caption?: string | null;
  /** The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay. */
  disappearing_seconds?: number | null;
  file: Media;
  /** Show the message as forwarded. */
  forwarded?: boolean;
  /** Your own id for this message, made with `messages.new_id`. One is made up when you leave it out. */
  id?: string | null;
  /** This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`. */
  important?: boolean;
  /** Mention everyone in the group without listing them. */
  mention_all?: boolean;
  /** People to mention. Write `@` and their number in the text where the name should appear. */
  mentions?: Array<Address>;
  /** Your own data about this message. It comes back with the message and in its webhooks. */
  metadata?: unknown;
  /** The id of the message this one answers. */
  reply_to?: string | null;
  /** Unix time in seconds to send the message at. It is sent at once when left out. */
  send_at?: number | null;
  /** Phone number with country code, a username such as `@demo`, or the address of a group or channel. */
  to: Destination;
  /** Show "typing" for this many seconds first, or "recording" before a voice note. At most 60. */
  typing_seconds?: number | null;
  /** Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk. */
  wait_seconds?: number;
};
/** Send an event that people can answer. */
export type SendEvent = {
  /** Send it at once, also outside the sending hours of this device. For a login code, for example. */
  any_hour?: boolean;
  /** A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone. */
  by_person?: boolean;
  /** Set when it was called off, which `messages.call_off` does. */
  canceled?: boolean;
  /** More about the event. */
  description?: string | null;
  /** The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay. */
  disappearing_seconds?: number | null;
  /** When the event ends, in Unix seconds. */
  ends_at?: number | null;
  /** Let people bring guests. */
  extra_guests?: boolean;
  /** Show the message as forwarded. */
  forwarded?: boolean;
  /** Your own id for this message, made with `messages.new_id`. One is made up when you leave it out. */
  id?: string | null;
  /** This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`. */
  important?: boolean;
  /** Where people join. A link of `calls.link` opens a WhatsApp call. */
  join_link?: string | null;
  /** Mention everyone in the group without listing them. */
  mention_all?: boolean;
  /** People to mention. Write `@` and their number in the text where the name should appear. */
  mentions?: Array<Address>;
  /** Your own data about this message. It comes back with the message and in its webhooks. */
  metadata?: unknown;
  /** What the event is called. */
  name: string;
  /** Where it is. */
  place?: Place | null;
  /** The id of the message this one answers. */
  reply_to?: string | null;
  /** Unix time in seconds to send the message at. It is sent at once when left out. */
  send_at?: number | null;
  /** Unix time in seconds. */
  starts_at: number;
  /** Phone number with country code, a username such as `@demo`, or the address of a group or channel. */
  to: Destination;
  /** Show "typing" for this many seconds first, or "recording" before a voice note. At most 60. */
  typing_seconds?: number | null;
  /** Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk. */
  wait_seconds?: number;
};
/** Send a form of several screens (a WhatsApp Flow) with a button that opens it. Only a number on the official API can. */
export type SendFlow = {
  /** Send it at once, also outside the sending hours of this device. For a login code, for example. */
  any_hour?: boolean;
  /** The text on the button that opens the form. */
  button: string;
  /** A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone. */
  by_person?: boolean;
  /** What the first screen gets to show. */
  data?: unknown;
  /** The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay. */
  disappearing_seconds?: number | null;
  /** Send a flow that is not published yet, to try it. */
  draft?: boolean;
  /** The id of the flow, or its name. */
  flow: string;
  /** A small grey line at the end. */
  footer?: string | null;
  /** Show the message as forwarded. */
  forwarded?: boolean;
  /** Your own id for this message, made with `messages.new_id`. One is made up when you leave it out. */
  id?: string | null;
  /** This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`. */
  important?: boolean;
  /** Mention everyone in the group without listing them. */
  mention_all?: boolean;
  /** People to mention. Write `@` and their number in the text where the name should appear. */
  mentions?: Array<Address>;
  /** Your own data about this message. It comes back with the message and in its webhooks. */
  metadata?: unknown;
  /** The id of the message this one answers. */
  reply_to?: string | null;
  /** The first screen. Without it, the endpoint of the flow is asked. */
  screen?: string | null;
  /** Unix time in seconds to send the message at. It is sent at once when left out. */
  send_at?: number | null;
  /** The words above the buttons, the cards or the list. */
  text: string;
  /** A bold line above the text. */
  title?: string | null;
  /** Phone number with country code, a username such as `@demo`, or the address of a group or channel. */
  to: Destination;
  /** Your own word for this one form. It comes back with the answers. */
  token?: string | null;
  /** Show "typing" for this many seconds first, or "recording" before a voice note. At most 60. */
  typing_seconds?: number | null;
  /** Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk. */
  wait_seconds?: number;
};
/** Send a short clip that plays in a loop without sound. GIF files are converted. */
export type SendGif = {
  /** Send it at once, also outside the sending hours of this device. For a login code, for example. */
  any_hour?: boolean;
  /** A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone. */
  by_person?: boolean;
  /** The words under the file. The marks for bold and italic work here too. */
  caption?: string | null;
  /** The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay. */
  disappearing_seconds?: number | null;
  file: Media;
  /** Show the message as forwarded. */
  forwarded?: boolean;
  /** Your own id for this message, made with `messages.new_id`. One is made up when you leave it out. */
  id?: string | null;
  /** This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`. */
  important?: boolean;
  /** Mention everyone in the group without listing them. */
  mention_all?: boolean;
  /** People to mention. Write `@` and their number in the text where the name should appear. */
  mentions?: Array<Address>;
  /** Your own data about this message. It comes back with the message and in its webhooks. */
  metadata?: unknown;
  /** The id of the message this one answers. */
  reply_to?: string | null;
  /** Unix time in seconds to send the message at. It is sent at once when left out. */
  send_at?: number | null;
  /** Phone number with country code, a username such as `@demo`, or the address of a group or channel. */
  to: Destination;
  /** Show "typing" for this many seconds first, or "recording" before a voice note. At most 60. */
  typing_seconds?: number | null;
  /** Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk. */
  wait_seconds?: number;
};
/** Send a private invitation to a group. */
export type SendGroupInvite = {
  /** Send it at once, also outside the sending hours of this device. For a login code, for example. */
  any_hour?: boolean;
  /** A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone. */
  by_person?: boolean;
  /** The words under the invitation. */
  caption?: string | null;
  /** The code at the end of the invite link, or the one a group operation returned for this person. */
  code: string;
  /** The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay. */
  disappearing_seconds?: number | null;
  /** When the invitation ends, in Unix seconds. */
  expires_at?: number | null;
  /** Show the message as forwarded. */
  forwarded?: boolean;
  group: Address;
  /** Your own id for this message, made with `messages.new_id`. One is made up when you leave it out. */
  id?: string | null;
  /** This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`. */
  important?: boolean;
  /** Mention everyone in the group without listing them. */
  mention_all?: boolean;
  /** People to mention. Write `@` and their number in the text where the name should appear. */
  mentions?: Array<Address>;
  /** Your own data about this message. It comes back with the message and in its webhooks. */
  metadata?: unknown;
  /** The name of the group, shown on the invitation. */
  name: string;
  /** The id of the message this one answers. */
  reply_to?: string | null;
  /** Unix time in seconds to send the message at. It is sent at once when left out. */
  send_at?: number | null;
  /** Phone number with country code, a username such as `@demo`, or the address of a group or channel. */
  to: Destination;
  /** Show "typing" for this many seconds first, or "recording" before a voice note. At most 60. */
  typing_seconds?: number | null;
  /** Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk. */
  wait_seconds?: number;
};
/** Send an image. */
export type SendImage = {
  /** Send it at once, also outside the sending hours of this device. For a login code, for example. */
  any_hour?: boolean;
  /** A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone. */
  by_person?: boolean;
  /** The words under the file. The marks for bold and italic work here too. */
  caption?: string | null;
  /** Shrink it to 1600 pixels first, like the phone app does. */
  compress?: boolean;
  /** The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay. */
  disappearing_seconds?: number | null;
  file: Media;
  /** Show the message as forwarded. */
  forwarded?: boolean;
  /** Your own id for this message, made with `messages.new_id`. One is made up when you leave it out. */
  id?: string | null;
  /** This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`. */
  important?: boolean;
  /** Mention everyone in the group without listing them. */
  mention_all?: boolean;
  /** People to mention. Write `@` and their number in the text where the name should appear. */
  mentions?: Array<Address>;
  /** Your own data about this message. It comes back with the message and in its webhooks. */
  metadata?: unknown;
  /** The id of the message this one answers. */
  reply_to?: string | null;
  /** Unix time in seconds to send the message at. It is sent at once when left out. */
  send_at?: number | null;
  /** Phone number with country code, a username such as `@demo`, or the address of a group or channel. */
  to: Destination;
  /** Show "typing" for this many seconds first, or "recording" before a voice note. At most 60. */
  typing_seconds?: number | null;
  /** It opens once and is gone. */
  view_once?: boolean;
  /** Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk. */
  wait_seconds?: number;
};
/** Send an invoice: an image or a PDF with a note, which phones show as a payment. */
export type SendInvoice = {
  /** Send it at once, also outside the sending hours of this device. For a login code, for example. */
  any_hour?: boolean;
  /** A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone. */
  by_person?: boolean;
  /** The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay. */
  disappearing_seconds?: number | null;
  file: Media;
  /** Show the message as forwarded. */
  forwarded?: boolean;
  /** Your own id for this message, made with `messages.new_id`. One is made up when you leave it out. */
  id?: string | null;
  /** This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`. */
  important?: boolean;
  /** Mention everyone in the group without listing them. */
  mention_all?: boolean;
  /** People to mention. Write `@` and their number in the text where the name should appear. */
  mentions?: Array<Address>;
  /** Your own data about this message. It comes back with the message and in its webhooks. */
  metadata?: unknown;
  /** A line that goes with it. */
  note?: string | null;
  /** The id of the message this one answers. */
  reply_to?: string | null;
  /** Unix time in seconds to send the message at. It is sent at once when left out. */
  send_at?: number | null;
  /** Phone number with country code, a username such as `@demo`, or the address of a group or channel. */
  to: Destination;
  /** Your own number of the invoice. */
  token?: string | null;
  /** Show "typing" for this many seconds first, or "recording" before a voice note. At most 60. */
  typing_seconds?: number | null;
  /** Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk. */
  wait_seconds?: number;
};
/** Send a link with a preview. What you leave out is read from the page. */
export type SendLink = {
  /** Send it at once, also outside the sending hours of this device. For a login code, for example. */
  any_hour?: boolean;
  /** A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone. */
  by_person?: boolean;
  /** The line under the title of the preview. */
  description?: string | null;
  /** The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay. */
  disappearing_seconds?: number | null;
  /** Show the message as forwarded. */
  forwarded?: boolean;
  /** Your own id for this message, made with `messages.new_id`. One is made up when you leave it out. */
  id?: string | null;
  /** This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`. */
  important?: boolean;
  /** Mention everyone in the group without listing them. */
  mention_all?: boolean;
  /** People to mention. Write `@` and their number in the text where the name should appear. */
  mentions?: Array<Address>;
  /** Your own data about this message. It comes back with the message and in its webhooks. */
  metadata?: unknown;
  picture?: Media | null;
  /** The id of the message this one answers. */
  reply_to?: string | null;
  /** Unix time in seconds to send the message at. It is sent at once when left out. */
  send_at?: number | null;
  /** Text above the link. */
  text?: string | null;
  /** The title of the preview. Without it the page is asked for one. */
  title?: string | null;
  /** Phone number with country code, a username such as `@demo`, or the address of a group or channel. */
  to: Destination;
  /** Show "typing" for this many seconds first, or "recording" before a voice note. At most 60. */
  typing_seconds?: number | null;
  /** The address, with `https://`. */
  url: string;
  /** Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk. */
  wait_seconds?: number;
};
/** Send a list that opens with a button. */
export type SendList = {
  /** Send it at once, also outside the sending hours of this device. For a login code, for example. */
  any_hour?: boolean;
  /** The text on the button that opens the list. */
  button: string;
  /** A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone. */
  by_person?: boolean;
  /** The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay. */
  disappearing_seconds?: number | null;
  /** A small grey line at the end. */
  footer?: string | null;
  /** Show the message as forwarded. */
  forwarded?: boolean;
  /** Your own id for this message, made with `messages.new_id`. One is made up when you leave it out. */
  id?: string | null;
  /** This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`. */
  important?: boolean;
  /** Mention everyone in the group without listing them. */
  mention_all?: boolean;
  /** People to mention. Write `@` and their number in the text where the name should appear. */
  mentions?: Array<Address>;
  /** Your own data about this message. It comes back with the message and in its webhooks. */
  metadata?: unknown;
  /** The id of the message this one answers. */
  reply_to?: string | null;
  /** 1 to 10 parts of the list, with 10 rows in all. */
  sections: Array<ListSection>;
  /** Unix time in seconds to send the message at. It is sent at once when left out. */
  send_at?: number | null;
  /** The words above the buttons, the cards or the list. */
  text: string;
  /** A bold line above the text. */
  title?: string | null;
  /** Phone number with country code, a username such as `@demo`, or the address of a group or channel. */
  to: Destination;
  /** Show "typing" for this many seconds first, or "recording" before a voice note. At most 60. */
  typing_seconds?: number | null;
  /** Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk. */
  wait_seconds?: number;
};
/** Send a live location. */
export type SendLiveLocation = {
  /** How exact the place is. */
  accuracy_meters?: number | null;
  /** Send it at once, also outside the sending hours of this device. For a login code, for example. */
  any_hour?: boolean;
  /** A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone. */
  by_person?: boolean;
  /** The words under the map. */
  caption?: string | null;
  /** The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay. */
  disappearing_seconds?: number | null;
  /** Show the message as forwarded. */
  forwarded?: boolean;
  /** Direction in degrees from north. */
  heading?: number | null;
  /** Your own id for this message, made with `messages.new_id`. One is made up when you leave it out. */
  id?: string | null;
  /** This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`. */
  important?: boolean;
  /** Degrees north, below zero for south. */
  latitude: number;
  /** Degrees east, below zero for west. */
  longitude: number;
  /** Mention everyone in the group without listing them. */
  mention_all?: boolean;
  /** People to mention. Write `@` and their number in the text where the name should appear. */
  mentions?: Array<Address>;
  /** Your own data about this message. It comes back with the message and in its webhooks. */
  metadata?: unknown;
  /** Shown on the message in place of the map. */
  picture?: Media | null;
  /** The id of the message this one answers. */
  reply_to?: string | null;
  /** Unix time in seconds to send the message at. It is sent at once when left out. */
  send_at?: number | null;
  /** Counts up with every update of the same live location. */
  sequence?: number;
  /** Meters per second. */
  speed?: number | null;
  /** Phone number with country code, a username such as `@demo`, or the address of a group or channel. */
  to: Destination;
  /** Show "typing" for this many seconds first, or "recording" before a voice note. At most 60. */
  typing_seconds?: number | null;
  /** Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk. */
  wait_seconds?: number;
};
/** Send a place on the map. */
export type SendLocation = {
  /** The street and town, shown under the name of the place. */
  address?: string | null;
  /** Send it at once, also outside the sending hours of this device. For a login code, for example. */
  any_hour?: boolean;
  /** A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone. */
  by_person?: boolean;
  /** The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay. */
  disappearing_seconds?: number | null;
  /** Show the message as forwarded. */
  forwarded?: boolean;
  /** Your own id for this message, made with `messages.new_id`. One is made up when you leave it out. */
  id?: string | null;
  /** This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`. */
  important?: boolean;
  /** Degrees north, below zero for south. */
  latitude: number;
  /** Degrees east, below zero for west. */
  longitude: number;
  /** Mention everyone in the group without listing them. */
  mention_all?: boolean;
  /** People to mention. Write `@` and their number in the text where the name should appear. */
  mentions?: Array<Address>;
  /** Your own data about this message. It comes back with the message and in its webhooks. */
  metadata?: unknown;
  /** The name of the place, shown above its address. */
  name?: string | null;
  /** Shown on the message in place of the map. */
  picture?: Media | null;
  /** The id of the message this one answers. */
  reply_to?: string | null;
  /** Unix time in seconds to send the message at. It is sent at once when left out. */
  send_at?: number | null;
  /** Phone number with country code, a username such as `@demo`, or the address of a group or channel. */
  to: Destination;
  /** Show "typing" for this many seconds first, or "recording" before a voice note. At most 60. */
  typing_seconds?: number | null;
  /** A page about the place. */
  url?: string | null;
  /** Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk. */
  wait_seconds?: number;
};
/** Ask where somebody is, with a button that sends their location. */
export type SendLocationRequest = {
  /** Send it at once, also outside the sending hours of this device. For a login code, for example. */
  any_hour?: boolean;
  /** A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone. */
  by_person?: boolean;
  /** The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay. */
  disappearing_seconds?: number | null;
  /** A small grey line at the end. */
  footer?: string | null;
  /** Show the message as forwarded. */
  forwarded?: boolean;
  /** Your own id for this message, made with `messages.new_id`. One is made up when you leave it out. */
  id?: string | null;
  /** This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`. */
  important?: boolean;
  /** Mention everyone in the group without listing them. */
  mention_all?: boolean;
  /** People to mention. Write `@` and their number in the text where the name should appear. */
  mentions?: Array<Address>;
  /** Your own data about this message. It comes back with the message and in its webhooks. */
  metadata?: unknown;
  /** The id of the message this one answers. */
  reply_to?: string | null;
  /** Unix time in seconds to send the message at. It is sent at once when left out. */
  send_at?: number | null;
  /** The words above the button that shares a place. */
  text: string;
  /** Phone number with country code, a username such as `@demo`, or the address of a group or channel. */
  to: Destination;
  /** Show "typing" for this many seconds first, or "recording" before a voice note. At most 60. */
  typing_seconds?: number | null;
  /** Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk. */
  wait_seconds?: number;
};
/** Send an order that was put together in a catalog. `business.order` reads its products with `order` and `token`. */
export type SendOrder = {
  /** Send it at once, also outside the sending hours of this device. For a login code, for example. */
  any_hour?: boolean;
  /** A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone. */
  by_person?: boolean;
  /** Three letters, such as `USD` or `EUR`. */
  currency?: string | null;
  /** The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay. */
  disappearing_seconds?: number | null;
  /** Show the message as forwarded. */
  forwarded?: boolean;
  /** Your own id for this message, made with `messages.new_id`. One is made up when you leave it out. */
  id?: string | null;
  /** This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`. */
  important?: boolean;
  /** How many products. */
  items?: number | null;
  /** Mention everyone in the group without listing them. */
  mention_all?: boolean;
  /** People to mention. Write `@` and their number in the text where the name should appear. */
  mentions?: Array<Address>;
  /** Your own data about this message. It comes back with the message and in its webhooks. */
  metadata?: unknown;
  /** The id of the order. */
  order: string;
  /** The id of the message this one answers. */
  reply_to?: string | null;
  /** The business that sells them. */
  seller?: string | null;
  /** Unix time in seconds to send the message at. It is sent at once when left out. */
  send_at?: number | null;
  /** The words above the buttons, the cards or the list. */
  text?: string | null;
  /** A bold line above the text. */
  title?: string | null;
  /** Phone number with country code, a username such as `@demo`, or the address of a group or channel. */
  to: Destination;
  /** Opens the order. WhatsApp makes it together with the id. */
  token: string;
  /** The total times 1000. */
  total_1000?: number | null;
  /** Show "typing" for this many seconds first, or "recording" before a voice note. At most 60. */
  typing_seconds?: number | null;
  /** Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk. */
  wait_seconds?: number;
};
/** Tell how far an order is that you sent a bill for. */
export type SendOrderStatus = {
  /** Send it at once, also outside the sending hours of this device. For a login code, for example. */
  any_hour?: boolean;
  /** A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone. */
  by_person?: boolean;
  /** The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay. */
  disappearing_seconds?: number | null;
  /** A small grey line at the end. */
  footer?: string | null;
  /** Show the message as forwarded. */
  forwarded?: boolean;
  /** Your own id for this message, made with `messages.new_id`. One is made up when you leave it out. */
  id?: string | null;
  /** This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`. */
  important?: boolean;
  /** Mention everyone in the group without listing them. */
  mention_all?: boolean;
  /** People to mention. Write `@` and their number in the text where the name should appear. */
  mentions?: Array<Address>;
  /** Your own data about this message. It comes back with the message and in its webhooks. */
  metadata?: unknown;
  /** Why, such as the reason it was cancelled. */
  note?: string | null;
  /** The `reference` of the bill. */
  reference: string;
  /** The id of the message this one answers. */
  reply_to?: string | null;
  /** Unix time in seconds to send the message at. It is sent at once when left out. */
  send_at?: number | null;
  status: OrderStep;
  /** The words above the buttons, the cards or the list. */
  text: string;
  /** Phone number with country code, a username such as `@demo`, or the address of a group or channel. */
  to: Destination;
  /** Show "typing" for this many seconds first, or "recording" before a voice note. At most 60. */
  typing_seconds?: number | null;
  /** Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk. */
  wait_seconds?: number;
};
/** Ask for money with WhatsApp's own payment request, in countries where WhatsApp can pay. */
export type SendPaymentRequest = {
  /** How much, in the currency, such as `125000` or `9.95`. */
  amount: number;
  /** Send it at once, also outside the sending hours of this device. For a login code, for example. */
  any_hour?: boolean;
  /** A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone. */
  by_person?: boolean;
  /** Three letters, such as `INR`. */
  currency: string;
  /** The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay. */
  disappearing_seconds?: number | null;
  /** Unix time in seconds. */
  expires_at?: number | null;
  /** Show the message as forwarded. */
  forwarded?: boolean;
  /** Your own id for this message, made with `messages.new_id`. One is made up when you leave it out. */
  id?: string | null;
  /** This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`. */
  important?: boolean;
  /** Mention everyone in the group without listing them. */
  mention_all?: boolean;
  /** People to mention. Write `@` and their number in the text where the name should appear. */
  mentions?: Array<Address>;
  /** Your own data about this message. It comes back with the message and in its webhooks. */
  metadata?: unknown;
  /** A line that goes with it. */
  note?: string | null;
  /** The id of the message this one answers. */
  reply_to?: string | null;
  /** Unix time in seconds to send the message at. It is sent at once when left out. */
  send_at?: number | null;
  /** Phone number with country code, a username such as `@demo`, or the address of a group or channel. */
  to: Destination;
  /** Show "typing" for this many seconds first, or "recording" before a voice note. At most 60. */
  typing_seconds?: number | null;
  /** Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk. */
  wait_seconds?: number;
};
/** Ask a person who hides their number to share it. */
export type SendPhoneRequest = {
  /** Send it at once, also outside the sending hours of this device. For a login code, for example. */
  any_hour?: boolean;
  /** A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone. */
  by_person?: boolean;
  /** The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay. */
  disappearing_seconds?: number | null;
  /** Show the message as forwarded. */
  forwarded?: boolean;
  /** Your own id for this message, made with `messages.new_id`. One is made up when you leave it out. */
  id?: string | null;
  /** This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`. */
  important?: boolean;
  /** Mention everyone in the group without listing them. */
  mention_all?: boolean;
  /** People to mention. Write `@` and their number in the text where the name should appear. */
  mentions?: Array<Address>;
  /** Your own data about this message. It comes back with the message and in its webhooks. */
  metadata?: unknown;
  /** The id of the message this one answers. */
  reply_to?: string | null;
  /** Unix time in seconds to send the message at. It is sent at once when left out. */
  send_at?: number | null;
  /** Phone number with country code, a username such as `@demo`, or the address of a group or channel. */
  to: Destination;
  /** Show "typing" for this many seconds first, or "recording" before a voice note. At most 60. */
  typing_seconds?: number | null;
  /** Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk. */
  wait_seconds?: number;
};
/** Send a poll. */
export type SendPoll = {
  /** Send it at once, also outside the sending hours of this device. For a login code, for example. */
  any_hour?: boolean;
  /** A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone. */
  by_person?: boolean;
  /** How many answers one person may pick. One when left out. */
  choices?: number;
  /** The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay. */
  disappearing_seconds?: number | null;
  /** When the voting ends, in seconds since 1970. A vote after it does not count. */
  ends_at?: number | null;
  /** Show the message as forwarded. */
  forwarded?: boolean;
  /** The people in the chat do not see who voted for what. You still do. */
  hidden_voters?: boolean;
  /** Your own id for this message, made with `messages.new_id`. One is made up when you leave it out. */
  id?: string | null;
  /** This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`. */
  important?: boolean;
  /** Mention everyone in the group without listing them. */
  mention_all?: boolean;
  /** People to mention. Write `@` and their number in the text where the name should appear. */
  mentions?: Array<Address>;
  /** Your own data about this message. It comes back with the message and in its webhooks. */
  metadata?: unknown;
  /** 2 to 12 answers. */
  options: Array<string>;
  /** What you ask. */
  question: string;
  /** The id of the message this one answers. */
  reply_to?: string | null;
  /** Unix time in seconds to send the message at. It is sent at once when left out. */
  send_at?: number | null;
  /** Phone number with country code, a username such as `@demo`, or the address of a group or channel. */
  to: Destination;
  /** Show "typing" for this many seconds first, or "recording" before a voice note. At most 60. */
  typing_seconds?: number | null;
  /** Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk. */
  wait_seconds?: number;
};
/** Send a product of a WhatsApp catalog. */
export type SendProduct = {
  /** Send it at once, also outside the sending hours of this device. For a login code, for example. */
  any_hour?: boolean;
  /** A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone. */
  by_person?: boolean;
  /** Three letters, such as `USD`. */
  currency?: string | null;
  /** The words under the name of the product. */
  description?: string | null;
  /** The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay. */
  disappearing_seconds?: number | null;
  file?: Media | null;
  /** A small grey line at the end. */
  footer?: string | null;
  /** Show the message as forwarded. */
  forwarded?: boolean;
  /** Your own id for this message, made with `messages.new_id`. One is made up when you leave it out. */
  id?: string | null;
  /** This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`. */
  important?: boolean;
  /** Mention everyone in the group without listing them. */
  mention_all?: boolean;
  /** People to mention. Write `@` and their number in the text where the name should appear. */
  mentions?: Array<Address>;
  /** Your own data about this message. It comes back with the message and in its webhooks. */
  metadata?: unknown;
  /** The business that owns the catalog. */
  owner: Address;
  /** The price in the currency, such as `125000` or `9.95`. */
  price?: number | null;
  /** The id of the product in your catalog. */
  product_id: string;
  /** The id of the message this one answers. */
  reply_to?: string | null;
  /** Lower than the price, which is then shown crossed out. */
  sale_price?: number | null;
  /** Unix time in seconds to send the message at. It is sent at once when left out. */
  send_at?: number | null;
  /** The words under the product. */
  text?: string | null;
  /** The name of the product. */
  title: string;
  /** Phone number with country code, a username such as `@demo`, or the address of a group or channel. */
  to: Destination;
  /** Show "typing" for this many seconds first, or "recording" before a voice note. At most 60. */
  typing_seconds?: number | null;
  /** A page about the product. */
  url?: string | null;
  /** Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk. */
  wait_seconds?: number;
};
/** Send several products of a WhatsApp catalog in one message. */
export type SendProducts = {
  /** Send it at once, also outside the sending hours of this device. For a login code, for example. */
  any_hour?: boolean;
  /** The text on the button that opens the list. */
  button: string;
  /** A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone. */
  by_person?: boolean;
  /** The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay. */
  disappearing_seconds?: number | null;
  /** A small grey line at the end. */
  footer?: string | null;
  /** Show the message as forwarded. */
  forwarded?: boolean;
  /** Your own id for this message, made with `messages.new_id`. One is made up when you leave it out. */
  id?: string | null;
  /** This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`. */
  important?: boolean;
  /** Mention everyone in the group without listing them. */
  mention_all?: boolean;
  /** People to mention. Write `@` and their number in the text where the name should appear. */
  mentions?: Array<Address>;
  /** Your own data about this message. It comes back with the message and in its webhooks. */
  metadata?: unknown;
  /** The business that owns the catalog. */
  owner: Address;
  /** The id of the message this one answers. */
  reply_to?: string | null;
  /** At most 30 products in all. The picture of the first one is on the message. */
  sections: Array<ProductGroup>;
  /** Unix time in seconds to send the message at. It is sent at once when left out. */
  send_at?: number | null;
  /** The words above the buttons, the cards or the list. */
  text: string;
  /** A bold line above the text. */
  title?: string | null;
  /** Phone number with country code, a username such as `@demo`, or the address of a group or channel. */
  to: Destination;
  /** Show "typing" for this many seconds first, or "recording" before a voice note. At most 60. */
  typing_seconds?: number | null;
  /** Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk. */
  wait_seconds?: number;
};
/** Send a quiz: a poll with one right answer. */
export type SendQuiz = {
  /** Send it at once, also outside the sending hours of this device. For a login code, for example. */
  any_hour?: boolean;
  /** A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone. */
  by_person?: boolean;
  /** The right answer, written exactly like in `options`. */
  correct: string;
  /** The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay. */
  disappearing_seconds?: number | null;
  /** Show the message as forwarded. */
  forwarded?: boolean;
  /** Your own id for this message, made with `messages.new_id`. One is made up when you leave it out. */
  id?: string | null;
  /** This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`. */
  important?: boolean;
  /** Mention everyone in the group without listing them. */
  mention_all?: boolean;
  /** People to mention. Write `@` and their number in the text where the name should appear. */
  mentions?: Array<Address>;
  /** Your own data about this message. It comes back with the message and in its webhooks. */
  metadata?: unknown;
  /** The answers people choose from, 2 to 12. */
  options: Array<string>;
  /** What you ask. */
  question: string;
  /** The id of the message this one answers. */
  reply_to?: string | null;
  /** Unix time in seconds to send the message at. It is sent at once when left out. */
  send_at?: number | null;
  /** Phone number with country code, a username such as `@demo`, or the address of a group or channel. */
  to: Destination;
  /** Show "typing" for this many seconds first, or "recording" before a voice note. At most 60. */
  typing_seconds?: number | null;
  /** Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk. */
  wait_seconds?: number;
};
/** Send anything WhatsApp can carry, written in the form of WhatsApp's own protocol. `messages.raw` shows the form of a message you have. */
export type SendRaw = {
  /** Send it at once, also outside the sending hours of this device. For a login code, for example. */
  any_hour?: boolean;
  /** A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone. */
  by_person?: boolean;
  /** The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay. */
  disappearing_seconds?: number | null;
  /** Show the message as forwarded. */
  forwarded?: boolean;
  /** Your own id for this message, made with `messages.new_id`. One is made up when you leave it out. */
  id?: string | null;
  /** This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`. */
  important?: boolean;
  /** Mention everyone in the group without listing them. */
  mention_all?: boolean;
  /** People to mention. Write `@` and their number in the text where the name should appear. */
  mentions?: Array<Address>;
  /** Such as `{"extendedTextMessage": {"text": "Hello"}}`. Bytes are base64. It goes out as it is, without mentions or an answer added. */
  message: unknown;
  /** Your own data about this message. It comes back with the message and in its webhooks. */
  metadata?: unknown;
  /** The id of the message this one answers. */
  reply_to?: string | null;
  /** Unix time in seconds to send the message at. It is sent at once when left out. */
  send_at?: number | null;
  /** Phone number with country code, a username such as `@demo`, or the address of a group or channel. */
  to: Destination;
  /** Show "typing" for this many seconds first, or "recording" before a voice note. At most 60. */
  typing_seconds?: number | null;
  /** Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk. */
  wait_seconds?: number;
};
/** Plan a call that people can say yes to. `messages.call_off` takes it back. */
export type SendScheduledCall = {
  /** Send it at once, also outside the sending hours of this device. For a login code, for example. */
  any_hour?: boolean;
  /** A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone. */
  by_person?: boolean;
  /** Set when it was called off, which `messages.call_off` does. */
  canceled?: boolean;
  /** The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay. */
  disappearing_seconds?: number | null;
  /** Show the message as forwarded. */
  forwarded?: boolean;
  /** Your own id for this message, made with `messages.new_id`. One is made up when you leave it out. */
  id?: string | null;
  /** This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`. */
  important?: boolean;
  /** Mention everyone in the group without listing them. */
  mention_all?: boolean;
  /** People to mention. Write `@` and their number in the text where the name should appear. */
  mentions?: Array<Address>;
  /** Your own data about this message. It comes back with the message and in its webhooks. */
  metadata?: unknown;
  /** The id of the message this one answers. */
  reply_to?: string | null;
  /** Unix time in seconds to send the message at. It is sent at once when left out. */
  send_at?: number | null;
  /** Unix time in seconds. */
  starts_at: number;
  /** A bold line above the text. */
  title: string;
  /** Phone number with country code, a username such as `@demo`, or the address of a group or channel. */
  to: Destination;
  /** Show "typing" for this many seconds first, or "recording" before a voice note. At most 60. */
  typing_seconds?: number | null;
  /** A call with pictures. */
  video?: boolean;
  /** Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk. */
  wait_seconds?: number;
};
/** Send a sticker. Images, GIFs and short videos are converted. */
export type SendSticker = {
  /** Send it at once, also outside the sending hours of this device. For a login code, for example. */
  any_hour?: boolean;
  /** A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone. */
  by_person?: boolean;
  /** The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay. */
  disappearing_seconds?: number | null;
  file: Media;
  /** Show the message as forwarded. */
  forwarded?: boolean;
  /** Your own id for this message, made with `messages.new_id`. One is made up when you leave it out. */
  id?: string | null;
  /** This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`. */
  important?: boolean;
  /** Mention everyone in the group without listing them. */
  mention_all?: boolean;
  /** People to mention. Write `@` and their number in the text where the name should appear. */
  mentions?: Array<Address>;
  /** Your own data about this message. It comes back with the message and in its webhooks. */
  metadata?: unknown;
  /** The id of the message this one answers. */
  reply_to?: string | null;
  /** Unix time in seconds to send the message at. It is sent at once when left out. */
  send_at?: number | null;
  /** Phone number with country code, a username such as `@demo`, or the address of a group or channel. */
  to: Destination;
  /** Show "typing" for this many seconds first, or "recording" before a voice note. At most 60. */
  typing_seconds?: number | null;
  /** Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk. */
  wait_seconds?: number;
};
/** Send a template that Meta approved, the only way to write first with a number on the official API. `cloud.templates` lists them. */
export type SendTemplate = {
  /** Send it at once, also outside the sending hours of this device. For a login code, for example. */
  any_hour?: boolean;
  /** A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone. */
  by_person?: boolean;
  /** What fills the blanks, in Meta's own form: `[{"type": "body", "parameters": [{"type": "text", "text": "Ben"}]}]`. */
  components?: Array<unknown>;
  /** The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay. */
  disappearing_seconds?: number | null;
  /** Show the message as forwarded. */
  forwarded?: boolean;
  /** Your own id for this message, made with `messages.new_id`. One is made up when you leave it out. */
  id?: string | null;
  /** This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`. */
  important?: boolean;
  /** The language of the template as Meta writes it, such as `id` or `en_US`. */
  language: string;
  /** Mention everyone in the group without listing them. */
  mention_all?: boolean;
  /** People to mention. Write `@` and their number in the text where the name should appear. */
  mentions?: Array<Address>;
  /** Your own data about this message. It comes back with the message and in its webhooks. */
  metadata?: unknown;
  /** The name of the template, from `cloud.templates`. */
  name: string;
  /** The id of the message this one answers. */
  reply_to?: string | null;
  /** Unix time in seconds to send the message at. It is sent at once when left out. */
  send_at?: number | null;
  /** Phone number with country code, a username such as `@demo`, or the address of a group or channel. */
  to: Destination;
  /** Show "typing" for this many seconds first, or "recording" before a voice note. At most 60. */
  typing_seconds?: number | null;
  /** Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk. */
  wait_seconds?: number;
};
/** Send a text message to a person, group or channel. */
export type SendText = {
  /** Send it at once, also outside the sending hours of this device. For a login code, for example. */
  any_hour?: boolean;
  /** A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone. */
  by_person?: boolean;
  /** The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay. */
  disappearing_seconds?: number | null;
  /** Show the message as forwarded. */
  forwarded?: boolean;
  /** Your own id for this message, made with `messages.new_id`. One is made up when you leave it out. */
  id?: string | null;
  /** This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`. */
  important?: boolean;
  /** Show a preview of the first link in the text. */
  link_preview?: boolean;
  /** Mention everyone in the group without listing them. */
  mention_all?: boolean;
  /** People to mention. Write `@` and their number in the text where the name should appear. */
  mentions?: Array<Address>;
  /** Your own data about this message. It comes back with the message and in its webhooks. */
  metadata?: unknown;
  /** The id of the message this one answers. */
  reply_to?: string | null;
  /** Unix time in seconds to send the message at. It is sent at once when left out. */
  send_at?: number | null;
  /** The words. `*bold*`, `_italic_`, `~struck~` and `` `code` `` work as in the app. */
  text: string;
  /** Phone number with country code, a username such as `@demo`, or the address of a group or channel. */
  to: Destination;
  /** Show "typing" for this many seconds first, or "recording" before a voice note. At most 60. */
  typing_seconds?: number | null;
  /** Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk. */
  wait_seconds?: number;
};
/** Send a video. */
export type SendVideo = {
  /** Send it at once, also outside the sending hours of this device. For a login code, for example. */
  any_hour?: boolean;
  /** A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone. */
  by_person?: boolean;
  /** The words under the file. The marks for bold and italic work here too. */
  caption?: string | null;
  /** Shrink it to 1280 pixels first, like the phone app does. */
  compress?: boolean;
  /** The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay. */
  disappearing_seconds?: number | null;
  file: Media;
  /** Show the message as forwarded. */
  forwarded?: boolean;
  /** Your own id for this message, made with `messages.new_id`. One is made up when you leave it out. */
  id?: string | null;
  /** This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`. */
  important?: boolean;
  /** Mention everyone in the group without listing them. */
  mention_all?: boolean;
  /** People to mention. Write `@` and their number in the text where the name should appear. */
  mentions?: Array<Address>;
  /** Your own data about this message. It comes back with the message and in its webhooks. */
  metadata?: unknown;
  /** The id of the message this one answers. */
  reply_to?: string | null;
  /** Unix time in seconds to send the message at. It is sent at once when left out. */
  send_at?: number | null;
  /** Phone number with country code, a username such as `@demo`, or the address of a group or channel. */
  to: Destination;
  /** Show "typing" for this many seconds first, or "recording" before a voice note. At most 60. */
  typing_seconds?: number | null;
  /** It opens once and is gone. */
  view_once?: boolean;
  /** Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk. */
  wait_seconds?: number;
};
/** Send a round video note. */
export type SendVideoNote = {
  /** Send it at once, also outside the sending hours of this device. For a login code, for example. */
  any_hour?: boolean;
  /** A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone. */
  by_person?: boolean;
  /** The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay. */
  disappearing_seconds?: number | null;
  file: Media;
  /** Show the message as forwarded. */
  forwarded?: boolean;
  /** Your own id for this message, made with `messages.new_id`. One is made up when you leave it out. */
  id?: string | null;
  /** This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`. */
  important?: boolean;
  /** Mention everyone in the group without listing them. */
  mention_all?: boolean;
  /** People to mention. Write `@` and their number in the text where the name should appear. */
  mentions?: Array<Address>;
  /** Your own data about this message. It comes back with the message and in its webhooks. */
  metadata?: unknown;
  /** The id of the message this one answers. */
  reply_to?: string | null;
  /** Unix time in seconds to send the message at. It is sent at once when left out. */
  send_at?: number | null;
  /** Phone number with country code, a username such as `@demo`, or the address of a group or channel. */
  to: Destination;
  /** Show "typing" for this many seconds first, or "recording" before a voice note. At most 60. */
  typing_seconds?: number | null;
  /** Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk. */
  wait_seconds?: number;
};
/** Send a voice note. Any audio file is converted. */
export type SendVoice = {
  /** Send it at once, also outside the sending hours of this device. For a login code, for example. */
  any_hour?: boolean;
  /** A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone. */
  by_person?: boolean;
  /** The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay. */
  disappearing_seconds?: number | null;
  file: Media;
  /** Show the message as forwarded. */
  forwarded?: boolean;
  /** Your own id for this message, made with `messages.new_id`. One is made up when you leave it out. */
  id?: string | null;
  /** This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`. */
  important?: boolean;
  /** Mention everyone in the group without listing them. */
  mention_all?: boolean;
  /** People to mention. Write `@` and their number in the text where the name should appear. */
  mentions?: Array<Address>;
  /** Your own data about this message. It comes back with the message and in its webhooks. */
  metadata?: unknown;
  /** The id of the message this one answers. */
  reply_to?: string | null;
  /** Unix time in seconds to send the message at. It is sent at once when left out. */
  send_at?: number | null;
  /** Phone number with country code, a username such as `@demo`, or the address of a group or channel. */
  to: Destination;
  /** Show "typing" for this many seconds first, or "recording" before a voice note. At most 60. */
  typing_seconds?: number | null;
  /** It opens once and is gone. */
  view_once?: boolean;
  /** Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk. */
  wait_seconds?: number;
};
/** The message that WhatsApp accepted. */
export type Sent = {
  id: string;
};
export type ServerInfo = {
  /** The kind of processor, such as `x86_64`, `aarch64` or `arm`. */
  arch: string;
  /** Whether sound and video can be converted here, which needs ffmpeg. Pictures always can. */
  can_convert: boolean;
  /** Whether a speech server is set, for `speech.say` and for writing down what people say. */
  can_speak: boolean;
  /** Whether `server.update` works here. It needs Linux on a 64-bit Intel, AMD or ARM processor or on 32-bit ARM. */
  can_update: boolean;
  /** The address with a certificate of its own, from `WAVEPOST_HTTPS`, once that works. */
  https_address: string | null;
  /** The largest file it takes, in bytes. */
  max_file_bytes: number;
  /** The same for a day. Nothing means that it grows with the age of the number: 20 on the first day, 400 after two weeks, no limit after a month. 0 means no limit. */
  new_chats_per_day: number | null;
  /** How many people a number may write to for the first time in a minute, when its own settings do not say it. */
  new_chats_per_minute: number;
  os: string;
  /** A newer version, when one is out. */
  update: Release | null;
  /** When the newest version was looked up, which happens once a day. Nothing when that is turned off, or nobody answered yet. */
  update_checked_at: number | null;
  /** The last update that did not come up, after which the version before went on. */
  update_failed: Failed | null;
  version: string;
  /** The version of WhatsApp Web that this one was made for. It follows newer ones by itself. */
  whatsapp_web_version: string;
};
/** The program that answers. `type` says which one. */
export type Service = {
  type: "practice";
} | {
  headers?: Record<string, string>;
  /** Sent as `Authorization: Bearer`. Never shown again. */
  key?: string | null;
  type: "http";
  url: string;
} | {
  /** The password for basic authentication, or a bearer token when there is no `user`. Never shown again. */
  key?: string | null;
  type: "n8n";
  url: string;
  /** For basic authentication. */
  user?: string | null;
} | {
  type: "typebot";
  /** The public name of the flow: the last part of its address. */
  typebot: string;
  /** Where the viewer of Typebot is, such as `https://typebot.io` or `https://bot.example.com`. */
  url: string;
} | {
  app?: DifyApp;
  /** The input of a workflow or completion app that takes the message. `query` when left out. */
  input?: string | null;
  /** The API key of the app. Never shown again. */
  key?: string | null;
  /** The output of a workflow that holds the answer. Its first text when left out. */
  output?: string | null;
  type: "dify";
  /** Such as `https://api.dify.ai/v1`. */
  url: string;
} | {
  key?: string | null;
  type: "flowise";
  /** The address of the prediction: `https://…/api/v1/prediction/…`. */
  url: string;
} | {
  api?: OpenaiApi;
  /** Who the bot is and what it knows. Places such as `{{name}}` are filled in. */
  instructions?: string;
  key?: string | null;
  /** Let the bot hand the chat to a person by itself. */
  may_call_person?: boolean;
  model?: string;
  /** Sent along with each request, such as `{"temperature": 0.3}` or a saved `prompt`. */
  more?: Record<string, unknown>;
  /** How many earlier messages of the conversation it reads each time. 20 when left out. */
  remember?: number | null;
  /** What the bot may ask your programs while it thinks of an answer. */
  tools?: Array<Tool>;
  type: "openai";
  /** `https://api.openai.com/v1` when left out. */
  url?: string | null;
} | {
  key?: string | null;
  type: "langflow";
  /** The address of the run: `https://…/api/v1/run/…`. */
  url: string;
} | {
  /** Sent as `x-api-key` and as a bearer token. Never shown again. */
  key?: string | null;
  type: "a2a";
  url: string;
} | {
  /** For CX: `projects/…/locations/…/agents/…`. Leave it out for ES. */
  agent?: string | null;
  /** The key file of a service account, as text. Never shown again. */
  key?: string | null;
  /** Such as `en` or `id`. `en` when left out. */
  language?: string | null;
  type: "dialogflow";
  /** Another address of the API. */
  url?: string | null;
} | {
  key?: string | null;
  type: "voiceflow";
  url?: string | null;
  /** `production` when left out. */
  version?: string | null;
} | {
  type: "botpress";
  /** The webhook address of the Chat integration: `https://chat.botpress.cloud/…`. */
  url: string;
} | {
  /** The token of the server, when it has one. */
  key?: string | null;
  type: "rasa";
  /** Such as `https://rasa.example.com`. */
  url: string;
} | {
  /** The secret of the Direct Line channel. Never shown again. */
  key?: string | null;
  type: "direct_line";
  url?: string | null;
};
/** The program that answers. `type` says which one. */
export type ServiceAnswer = {
  type: "practice";
} | {
  headers: Record<string, string>;
  /** Sent as `Authorization: Bearer`. Never shown again. */
  key: string | null;
  type: "http";
  url: string;
} | {
  /** The password for basic authentication, or a bearer token when there is no `user`. Never shown again. */
  key: string | null;
  type: "n8n";
  url: string;
  /** For basic authentication. */
  user: string | null;
} | {
  type: "typebot";
  /** The public name of the flow: the last part of its address. */
  typebot: string;
  /** Where the viewer of Typebot is, such as `https://typebot.io` or `https://bot.example.com`. */
  url: string;
} | {
  app: DifyApp;
  /** The input of a workflow or completion app that takes the message. `query` when left out. */
  input: string | null;
  /** The API key of the app. Never shown again. */
  key: string | null;
  /** The output of a workflow that holds the answer. Its first text when left out. */
  output: string | null;
  type: "dify";
  /** Such as `https://api.dify.ai/v1`. */
  url: string;
} | {
  key: string | null;
  type: "flowise";
  /** The address of the prediction: `https://…/api/v1/prediction/…`. */
  url: string;
} | {
  api: OpenaiApi;
  /** Who the bot is and what it knows. Places such as `{{name}}` are filled in. */
  instructions: string;
  key: string | null;
  /** Let the bot hand the chat to a person by itself. */
  may_call_person: boolean;
  model: string;
  /** Sent along with each request, such as `{"temperature": 0.3}` or a saved `prompt`. */
  more: Record<string, unknown>;
  /** How many earlier messages of the conversation it reads each time. 20 when left out. */
  remember: number | null;
  /** What the bot may ask your programs while it thinks of an answer. */
  tools: Array<ToolAnswer>;
  type: "openai";
  /** `https://api.openai.com/v1` when left out. */
  url: string | null;
} | {
  key: string | null;
  type: "langflow";
  /** The address of the run: `https://…/api/v1/run/…`. */
  url: string;
} | {
  /** Sent as `x-api-key` and as a bearer token. Never shown again. */
  key: string | null;
  type: "a2a";
  url: string;
} | {
  /** For CX: `projects/…/locations/…/agents/…`. Leave it out for ES. */
  agent: string | null;
  /** The key file of a service account, as text. Never shown again. */
  key: string | null;
  /** Such as `en` or `id`. `en` when left out. */
  language: string | null;
  type: "dialogflow";
  /** Another address of the API. */
  url: string | null;
} | {
  key: string | null;
  type: "voiceflow";
  url: string | null;
  /** `production` when left out. */
  version: string | null;
} | {
  type: "botpress";
  /** The webhook address of the Chat integration: `https://chat.botpress.cloud/…`. */
  url: string;
} | {
  /** The token of the server, when it has one. */
  key: string | null;
  type: "rasa";
  /** Such as `https://rasa.example.com`. */
  url: string;
} | {
  /** The secret of the Direct Line channel. Never shown again. */
  key: string | null;
  type: "direct_line";
  url: string | null;
};
export type SetProxy = {
  /** Such as `socks5://user:password@host:1080`. Also http and https. Nothing removes it, and the number goes through one of the shared list again. `direct` goes without any proxy, whatever the list holds. */
  proxy?: string | null;
};
export type Several = {
  /** The ids. Leave it out for every device that this key may use. */
  devices?: Array<string> | null;
};
export type SheetScript = {
  /** The text to paste under Extensions, Apps Script in the sheet. */
  script: string;
  /** For the field `secret` of the webhook with the form `google_sheets`. */
  secret: string;
};
/** A tab of a connected Google Sheet. Its first line names the columns, and one of them is `phone`. */
export type SheetTab = {
  /** The name of the tab. */
  tab: string;
  /** The id of the webhook with the form `google_sheets`. */
  webhook: string;
};
export type SignUp = {
  /** The id of your app at Meta. */
  app_id: string;
  /** The secret of your app at Meta. */
  app_secret: string;
  /** The code that the sign-up window of Meta gave to your page. It works for 30 seconds. */
  code: string;
  /** Another address for Meta's API, for a proxy of your own or for tests. */
  server?: string | null;
};
/** Why a bot leaves a message alone. */
export type Silent = "words" | "hours";
/** What the other side hears from the first second. */
export type Sound = "silence" | "tone" | "client";
export type Start = {
  /** Hang up when the file is over. */
  hang_up_after?: boolean;
  /** A sound file that plays once the call is answered, at most 10 minutes. */
  play?: Media | null;
  /** Record both sides from the answer on. Set it only when everyone on the call agreed. */
  record_with_consent?: boolean;
  /** Words to speak once the call is answered, instead of a file. They need a speech server in the settings. */
  say?: string | null;
  sound?: Sound;
  to: Address;
  /** Pictures need a client on both sockets, so `sound` must be `client`. */
  video?: boolean;
  /** The voice for `say`, one of `speech.voices`. */
  voice?: string | null;
};
export type State = "ended" | "calling" | "ringing" | "connecting" | "active";
export type Stats = {
  /** The chats with the most messages. */
  busiest: Array<Busy>;
  /** Chats with at least one message in this time. */
  chats: number;
  /** Of those that were to be sent. */
  failed: number;
  /** All messages by hour of the day, 24 numbers that begin at midnight. */
  hours: Array<number>;
  /** How many of each kind, such as `text` or `image`. */
  kinds: Record<string, number>;
  received: number;
  sent: number;
  /** Unix seconds. */
  since: number;
  /** Every day or hour of the time, the oldest first, also those without a message. */
  times: Array<Period>;
  /** For one group: who wrote most. */
  writers?: Array<Busy>;
};
export type StatusFile = {
  /** Who can see it. Everyone in the address book when left out. */
  audience?: Array<Address>;
  /** The words under the file. The marks for bold and italic work here too. */
  caption?: string | null;
  file: Media;
  /** Post it in the status of this group. Its members see it, and `audience` stays empty. */
  group?: Address | null;
  /** Let the people who see it share it further. */
  reshare?: boolean;
  /** Unix time in seconds to post it at. It is posted at once when left out. */
  send_at?: number | null;
  /** Wait up to this many seconds for WhatsApp's answer. */
  wait_seconds?: number;
};
export type StatusText = {
  /** Who can see it. Everyone in the address book when left out. */
  audience?: Array<Address>;
  /** The colour behind the text, such as `#1F7A5C`. */
  background?: string | null;
  /** The colour of the text. White when left out. */
  color?: string | null;
  /** The letters of the status. */
  font?: Font;
  /** Post it in the status of this group. Its members see it, and `audience` stays empty. */
  group?: Address | null;
  /** Show the page behind the first link in the text, with its picture. */
  link_preview?: boolean;
  /** Let the people who see it share it further. */
  reshare?: boolean;
  /** Unix time in seconds to post it at. It is posted at once when left out. */
  send_at?: number | null;
  /** The words of the status. */
  text: string;
  /** Wait up to this many seconds for WhatsApp's answer. */
  wait_seconds?: number;
};
export type StatusVoice = {
  /** Who can hear it. Everyone in the address book when left out. */
  audience?: Array<Address>;
  file: Media;
  /** Post it in the status of this group. Its members see it, and `audience` stays empty. */
  group?: Address | null;
  /** Let the people who see it share it further. */
  reshare?: boolean;
  /** Unix time in seconds to post it at. It is posted at once when left out. */
  send_at?: number | null;
  /** Wait up to this many seconds for WhatsApp's answer. */
  wait_seconds?: number;
};
export type Step = {
  /** Milliseconds since the message came in. */
  after_ms: number;
  at: number;
  /** `queued`, `sending`, `accepted`, `delivered`, `read` or `failed`. */
  state: string;
  /** Why it waits or failed. */
  why?: string | null;
};
/** One step of an answer, as the person will see it. */
export type Step2 = {
  content: ContentAnswer;
  type: "message";
} | {
  seconds: number;
  type: "wait";
} | {
  type: "person";
} | {
  type: "end";
};
export type Stored = {
  /** Use it as `{"id": ...}` wherever an operation takes a file. */
  id: string;
  mime: string;
  size: number;
};
export type Story = {
  message: Message;
  /** What you can do now, in words. */
  next: string;
  steps: Array<Step>;
  /** What your webhooks were told about it, newest first. */
  webhooks: Array<Delivery>;
};
/** How the text of a status update looks. Colours are 0xAARRGGBB. */
export type Style = {
  background: number;
  color: number;
  font: Font;
};
export type Switched = {
  error?: string | null;
  id: string;
  ok: boolean;
};
export type SystemMetrics = {
  /** Only inside a container. */
  container_memory_bytes: number | null;
  container_memory_limit_bytes: number | null;
  /** Processor time used since the start. */
  cpu_seconds: number;
  disk_free_bytes: number;
  disk_total_bytes: number;
  /** How many files of messages are on this disk. */
  files: number;
  /** The size of `database`, `sessions` and `media`, at most a minute old. */
  folders: Record<string, number>;
  memory_bytes: number;
  threads: number;
};
/** One tag and the devices that carry it. */
export type Tag = {
  devices: Array<string>;
  tag: string;
};
/** Where a bot and one chat stand. */
export type Talk = {
  /** The bot that answers. Empty when none does and the chat is only paused. */
  bot: string | null;
  bot_name: string | null;
  chat: string;
  /** The answers the bot waits for, when it gave some to pick from. */
  choices: Array<string>;
  /** Names this conversation towards the program. The next one gets another. */
  conversation: string;
  last_at: number;
  /** The name of the person or group, when one is known. */
  name: string | null;
  paused: boolean;
  /** `person` when your side wrote, `request` for the API, `word` for a word, `bot` when the bot called a person, `ended` for the time between two conversations, `too_many` when two robots seem to talk. */
  paused_by: string | null;
  /** When the pause ends, in unix seconds. Empty when it lasts until somebody ends it. */
  paused_until: number | null;
  started_at: number;
  variables: Record<string, unknown>;
};
export type Tally = {
  count: number;
  option: string;
  voters: Array<string>;
};
export type Template = {
  content: ContentAnswer;
  id: string;
  updated_at: number;
  /** The names to fill in. */
  variables: Array<string>;
};
export type Tested = {
  /** Its place in the list of deliveries. */
  delivery: number | null;
  error: string | null;
  ok: boolean;
  status: number | null;
  took_ms: number;
};
export type ToAll = "archive" | "delete" | "read" | "clear";
/** A question the bot may ask one of your programs. */
export type Tool = {
  /** When to use it, for the bot. */
  description: string;
  headers?: Record<string, string>;
  /** Letters, digits and `_`, such as `find_order`. */
  name: string;
  /** JSON Schema of what the bot has to fill in. */
  parameters?: Record<string, unknown>;
  /** Gets a POST with what the bot filled in and who is writing. Its answer goes to the bot. */
  url: string;
};
/** A question the bot may ask one of your programs. */
export type ToolAnswer = {
  /** When to use it, for the bot. */
  description: string;
  headers: Record<string, string>;
  /** Letters, digits and `_`, such as `find_order`. */
  name: string;
  /** JSON Schema of what the bot has to fill in. */
  parameters: Record<string, unknown>;
  /** Gets a POST with what the bot filled in and who is writing. Its answer goes to the bot. */
  url: string;
};
/** A message to try the rules with. */
export type Trial = {
  /** As if it was written in a group. */
  group?: boolean;
  /** What somebody would write. */
  text: string;
};
/** What one rule does with the message of a trial. */
export type Tried = {
  fits: boolean;
  id: string;
  name: string;
  /** What would go out. */
  reply: ContentAnswer | null;
  /** Why it stays quiet. */
  why: string | null;
};
/** What a bot answered to a test. */
export type Tried2 = {
  /** Send it with the next text to go on with this conversation. */
  conversation: string;
  /** Set when the bot would leave such a message alone, and why. Nothing was asked then. Send `anyway` to ask. */
  silent?: Silent | null;
  steps: Array<Step2>;
  took_ms: number;
};
/** One attempt to hand an event over. Without an error the receiver took it. */
export type Try = {
  /** When it began, in Unix seconds. */
  at: number;
  error: string | null;
  /** Nothing when no answer came, and for a queue server, which knows no status codes. */
  status: number | null;
  took_ms: number;
};
export type TryCode = {
  /** What the person typed. Spaces do not matter. */
  code: string;
  /** The phone number the code went to. */
  to: Address;
};
export type Unlinked = {
  ok: boolean;
  /** WhatsApp did not confirm the goodbye, because the device was offline for example. The phone goes on listing it. */
  still_on_phone: boolean;
  todo?: string | null;
};
/** A number nobody used for a while. */
export type Unused = {
  id: string;
  jid: string | null;
  /** The time of its last message, or when it was added. */
  last_used_at: number;
};
export type Upload = {
  file: Media;
};
export type VerifyCode = {
  /** The digits that came by SMS or by voice. */
  code: string;
};
export type Voice = {
  gender: string | null;
  /** What to give as `voice`. */
  id: string;
  /** Such as `id-ID`. */
  language: string | null;
  name: string | null;
};
/** A message that waits for a person. */
export type Waiting = {
  /** The name of the key that wants to send it. Empty when the key is gone. */
  key: string;
  message: Message;
};
/** What a webhook wants. Kept as JSON, so a new filter needs no change of the table. */
export type Webhook = {
  /** Accept a certificate that cannot be verified. Only for a receiver on your own network. */
  accept_invalid_certificate: boolean;
  /** Only events of these chats. Empty means every chat. */
  chats: Array<Address>;
  /** Wait this many seconds after a message for more of the same chat, and give them in one event. Its `payload` is the first message, and `payload.messages` holds all of them. After a minute the event goes out in any case. */
  collect_seconds: number;
  created_at: number;
  /** Nothing means every device. */
  device: string | null;
  /** Put the file of a message into its event as base64 when it is at most this many megabytes. Zero puts in none. */
  embed_files_mb: number;
  /** Put the message as WhatsApp sent it into its event as `payload.raw`, in the same JSON that `messages.raw` gives, where bytes are base64. Missing when `messages.raw` has nothing for it either. */
  embed_raw: boolean;
  /** Put the name of the event behind the address, such as `/messages-upsert`. Only with the form of Evolution API. */
  event_in_address: boolean;
  /** Event names, or `message.*` for a group of them. Empty means every event but `message.sent`, so that a bot that answers everything never answers itself. */
  events: Array<string>;
  /** Whose form the events have. With `evolution_api` a receiver that was written for Evolution API goes on without a change, and `events` takes its names, such as `MESSAGES_UPSERT`. With `waha` the same goes for WAHA and names such as `message.any`, with `openwa` for OpenWA and names such as `message.received`, and with `wuzapi` or `wuzapi_json` for WuzAPI and names such as `ReadReceipt`. With `google_sheets` every message that came or went is a row in your Google Sheet: `url` is the address of the script in it and `secret` the key in that script. */
  form: Form;
  /** Set by `WAVEPOST_WEBHOOK`, so it is changed there. It hears every device that has no webhook of its own. */
  from_environment?: boolean;
  has_secret: boolean;
  /** Extra headers for the receiver, such as an authorization. */
  headers: Record<string, string>;
  id: string;
  /** Only messages of these kinds, such as `text` or `image`. Empty means every kind. Other events are not affected. */
  kinds: Array<string>;
  /** How the newest call that was tried went. */
  last?: Last | null;
  /** Take one event and no more, for a program that asks something and waits for the answer. The webhook is gone when that event was delivered or given up. */
  once: boolean;
  /** Pause this webhook by itself when this many events in a row could not be delivered. Zero never does. What comes meanwhile waits for up to a week, and one event is tried again at least every five minutes. When it is taken, all go on in their order. Saving the webhook, for example with `paused: false`, lets them go on at once. */
  pause_after_failures: number;
  paused: boolean;
  /** Set while it pauses by itself, see `pause_after_failures`. */
  paused_by_failures?: Pause | null;
  /** How many times an event is sent again when the receiver does not take it. Zero means one try and no more. Left out, it is ten times within about a day. */
  retries: number | null;
  /** Wait equally long before every new try: `retry_wait_seconds`, or five seconds without it. */
  retry_same_wait: boolean;
  /** Seconds before the second try. Each later wait is twice as long as the one before, up to eight hours. Left out, the waits go from five seconds to eight hours. */
  retry_wait_seconds: number | null;
  /** Signs every request. The server's own secret is used when you leave it out. */
  secret: string | null;
  skip_channels: boolean;
  /** Leave out chats with one person. */
  skip_direct: boolean;
  skip_groups: boolean;
  /** Leave out what this number sent itself. */
  skip_own: boolean;
  skip_statuses: boolean;
  /** Gone after this moment, in Unix seconds. */
  until: number | null;
  /** Where to send the events. Several addresses are separated by commas. A queue server can stand here too: `amqp://user:password@host/vhost?queue=name` for RabbitMQ, `nats://host/subject`, `kafka://host/topic`, `sqs://key:secret@sqs.region.amazonaws.com/account/queue` or `pusher://key:secret@host/app`. Its password is shown as `***`, and stays as it is when you save it that way. */
  url: string;
};
export type WebhookMetrics = {
  delivered: number;
  /** Attempts that the receiver did not accept. Most of them succeed later. */
  refused: number;
  waiting: number;
};
export type WhatsAppBot = {
  /** Its address, to write to it. */
  id: string;
  name: string | null;
  persona: string;
  /** The heading it stands under in the app. */
  section: string | null;
};
/** Send a piece of WhatsApp's own protocol. For an `iq` the answer comes back. */
export type WhatsAppNode = {
  node: Node;
};
/** Ask WhatsApp a question by the number of its document, or change something with it. */
export type WhatsAppQuery = {
  /** The number of the document, such as `9926858900719341`. */
  document: string;
  /** What the document is called. */
  name?: string | null;
  /** What the document asks for, as JSON. */
  variables?: unknown;
};
export type Where = "direct" | "groups" | "everywhere";
export type Whole = {
  id: string;
  /** The message in WhatsApp's own form, with its names for every field. Bytes are base64. */
  message: unknown;
};
/** What a webhook wants. Kept as JSON, so a new filter needs no change of the table. */
export type Wish = {
  /** Accept a certificate that cannot be verified. Only for a receiver on your own network. */
  accept_invalid_certificate?: boolean;
  /** Only events of these chats. Empty means every chat. */
  chats?: Array<Address>;
  /** Wait this many seconds after a message for more of the same chat, and give them in one event. Its `payload` is the first message, and `payload.messages` holds all of them. After a minute the event goes out in any case. */
  collect_seconds?: number;
  /** Put the file of a message into its event as base64 when it is at most this many megabytes. Zero puts in none. */
  embed_files_mb?: number;
  /** Put the message as WhatsApp sent it into its event as `payload.raw`, in the same JSON that `messages.raw` gives, where bytes are base64. Missing when `messages.raw` has nothing for it either. */
  embed_raw?: boolean;
  /** Put the name of the event behind the address, such as `/messages-upsert`. Only with the form of Evolution API. */
  event_in_address?: boolean;
  /** Event names, or `message.*` for a group of them. Empty means every event but `message.sent`, so that a bot that answers everything never answers itself. */
  events?: Array<string>;
  /** Whose form the events have. With `evolution_api` a receiver that was written for Evolution API goes on without a change, and `events` takes its names, such as `MESSAGES_UPSERT`. With `waha` the same goes for WAHA and names such as `message.any`, with `openwa` for OpenWA and names such as `message.received`, and with `wuzapi` or `wuzapi_json` for WuzAPI and names such as `ReadReceipt`. With `google_sheets` every message that came or went is a row in your Google Sheet: `url` is the address of the script in it and `secret` the key in that script. */
  form?: Form;
  /** Extra headers for the receiver, such as an authorization. */
  headers?: Record<string, string>;
  /** Only messages of these kinds, such as `text` or `image`. Empty means every kind. Other events are not affected. */
  kinds?: Array<string>;
  /** Take one event and no more, for a program that asks something and waits for the answer. The webhook is gone when that event was delivered or given up. */
  once?: boolean;
  /** Pause this webhook by itself when this many events in a row could not be delivered. Zero never does. What comes meanwhile waits for up to a week, and one event is tried again at least every five minutes. When it is taken, all go on in their order. Saving the webhook, for example with `paused: false`, lets them go on at once. */
  pause_after_failures?: number;
  paused?: boolean;
  /** How many times an event is sent again when the receiver does not take it. Zero means one try and no more. Left out, it is ten times within about a day. */
  retries?: number | null;
  /** Wait equally long before every new try: `retry_wait_seconds`, or five seconds without it. */
  retry_same_wait?: boolean;
  /** Seconds before the second try. Each later wait is twice as long as the one before, up to eight hours. Left out, the waits go from five seconds to eight hours. */
  retry_wait_seconds?: number | null;
  /** Signs every request. The server's own secret is used when you leave it out. */
  secret?: string | null;
  skip_channels?: boolean;
  /** Leave out chats with one person. */
  skip_direct?: boolean;
  skip_groups?: boolean;
  /** Leave out what this number sent itself. */
  skip_own?: boolean;
  skip_statuses?: boolean;
  /** Gone after this moment, in Unix seconds. */
  until?: number | null;
  /** Where to send the events. Several addresses are separated by commas. A queue server can stand here too: `amqp://user:password@host/vhost?queue=name` for RabbitMQ, `nats://host/subject`, `kafka://host/topic`, `sqs://key:secret@sqs.region.amazonaws.com/account/queue` or `pusher://key:secret@host/app`. Its password is shown as `***`, and stays as it is when you save it that way. */
  url?: string;
};
/** When a message arrives that fits, do this. Rules are tried in the order they were made. */
export type Wish2 = {
  /** Where the rule counts: `direct` for chats with one person, `groups` or `everywhere`. */
  chats?: Where;
  /** The same person sets this rule off once in this time. 60 when left out, so two robots cannot chat for ever. */
  cooldown_seconds?: number | null;
  /** Only the first message a person ever sends, for a welcome. */
  first_only?: boolean;
  /** Start this follow-up for the person. Nothing changes for somebody who is in the middle of it. */
  follow_up?: string | null;
  forward_to?: Address | null;
  /** Only messages from these people. */
  from?: Array<Address>;
  /** Try the rules after this one too. */
  go_on?: boolean;
  hours?: Hours | null;
  /** Only messages of these kinds, such as `voice` or `image`. Every kind when left out. */
  kinds?: Array<string>;
  /** Put this label on the chat. */
  label?: string | null;
  /** The message is marked as read. */
  mark_read?: boolean;
  /** `contains` one of the words, is `exact` one of them, `starts_with` one, or fits a `pattern`, a regular expression. */
  match?: Match;
  /** So many automatic answers one chat gets in an hour, and three times as many in a day. After that the rule is quiet there, because another robot is probably answering it. 20 when left out, 0 means no limit. */
  most_answers_per_hour?: number | null;
  /** What you call the rule in lists. */
  name?: string;
  /** The rule stays and does nothing. */
  paused?: boolean;
  /** Quote the message in the reply. */
  quote?: boolean;
  /** An emoji the message gets. */
  react?: string | null;
  /** `{{name}}`, `{{phone}}` and `{{text}}` are filled in. */
  reply?: Content | null;
  /** Show "typing" for this long before the reply. At most 30. */
  typing_seconds?: number;
  /** Upper and lower case count as the same. Empty means every message. */
  words?: Array<string>;
};
/** A program that answers the people who write to this number. */
export type Wish3 = {
  /** Where the bot answers: `direct` for chats with one person, `groups` or `everywhere`. */
  chats?: Where;
  choices?: Choices;
  /** Wait until the person wrote nothing for so many seconds, and give the bot everything at once. At most 60. */
  collect_seconds?: number;
  /** Words in an answer of the bot that end the conversation, such as `#end`. The person does not see them. */
  end_mark?: string | null;
  /** A conversation ends when nobody wrote for so many minutes. 1440 when left out, 0 means never. */
  ends_after_minutes?: number;
  /** Never these people and groups. */
  except?: Array<Address>;
  /** Where the bot's program reaches this gateway, such as `https://whatsapp.example.com`. With it the bot gets links to the files people send. They work for a day and need no key. */
  gateway_url?: string | null;
  /** Sent when a conversation ends by a word or by silence. */
  goodbye?: string | null;
  hours?: Hours | null;
  listen?: Listen | null;
  /** `contains` one of the words, is `exact` one of them, `starts_with` one, or fits a `pattern`, a regular expression. */
  match?: Match;
  /** More answers than this to one chat within an hour look like two robots that talk to each other, and the bot goes quiet there for an hour. 100 when left out, 0 means no limit. */
  most_answers_per_hour?: number;
  /** What you call the bot in lists. Customers do not see it. */
  name?: string;
  nudge?: Nudge | null;
  /** Sent when the bot cannot answer. */
  on_failure?: string | null;
  /** Only these people and groups. */
  only?: Array<Address>;
  /** In a group, answer only when somebody mentions this number or replies to it. */
  only_when_named?: boolean;
  /** Stay silent where your side wrote the first message of the last 24 hours. */
  only_when_they_start?: boolean;
  /** When your side writes exactly one of these in a chat, the bot is quiet there until it is resumed. */
  pause_words?: Array<string>;
  /** The bot stays and answers nobody. */
  paused?: boolean;
  /** Words in an answer of the bot that call a person, such as `#person`. The person does not see them. */
  person_mark?: string | null;
  /** Whoever writes exactly one of these gets a person. The bot is quiet from then on. */
  person_words?: Array<string>;
  /** So long the bot is quiet in a chat after a person of your side wrote there or was called. 60 when left out, 0 means it goes on at once, -1 means until it is resumed. */
  quiet_minutes_after_person?: number;
  /** Give emoji reactions to the bot too. */
  reactions?: boolean;
  /** A new conversation starts no sooner than so many minutes after the last one ended. */
  restart_after_minutes?: number;
  /** When your side writes exactly one of these in a chat, the bot answers there again. */
  resume_words?: Array<string>;
  /** The program that answers. */
  service?: Service;
  /** Every paragraph becomes its own message. */
  split?: boolean;
  /** Whoever writes exactly one of these ends the conversation. */
  stop_words?: Array<string>;
  /** Show "typing" while the bot thinks. */
  typing?: boolean;
  /** Show "typing" for so many seconds before each message of the answer. At most 30. */
  typing_seconds?: number;
  /** Your own values for the bot, next to what it knows about the person. */
  variables?: Record<string, unknown>;
  /** Words that start it. Empty means every message. Bots with words come before bots without. */
  words?: Array<string>;
};
/** What a plugin says about itself. */
export type WithSource = {
  about: string;
  created_at: number;
  /** The only device it hears and uses. Nothing for all of them. */
  device: string | null;
  /** The events it hears, with `message.*` for a group of them. */
  events: Array<string>;
  fields: Array<PluginField>;
  id: string;
  /** Why its last run failed. Nothing once a run ends well again, or after its settings changed. */
  last_error: string | null;
  last_error_at: number | null;
  last_sent_at: number | null;
  name: string;
  paused: boolean;
  /** Why WavePost paused it. Nothing when you did. */
  paused_because: string | null;
  /** What it may do. */
  permissions: Array<Scope>;
  /** The secrets that are filled in, by name. */
  secrets: Array<string>;
  /** How many messages it has sent since it was installed. */
  sent: number;
  /** Without the secrets. */
  settings: Record<string, unknown>;
  /** Of its source. */
  sha256: string;
  source: string;
  updated_at: number;
  version: string;
  /** The settings that have to be filled in before it does anything. */
  waits_for: Array<string>;
};
export type Words = {
  text: string;
};

/** The fields of every event, by its name. */
export interface Events {
  /** The campaign has finished. No message is waiting for WhatsApp to answer. Check the recipient counts for failures or skipped entries. */
  "blast.completed": {
    /** The campaign */
    id: string;
  };
  /** A campaign stopped by itself. */
  "blast.paused": {
    /** The campaign */
    id: string;
    /** Why */
    reason: string;
  };
  /** A talk with a bot is over. */
  "bot.ended": {
    /** The id of the bot */
    bot: string;
    /** Its name */
    bot_name: string;
    /** The chat */
    chat_id: string;
    /** The id of this talk */
    conversation: string;
    /** Why, such as `word`, `silence` or `request` */
    reason: string;
  };
  /** The service behind a bot gave no answer. */
  "bot.failed": {
    /** The id of the bot */
    bot: string;
    /** Its name */
    bot_name: string;
    /** The chat */
    chat_id: string;
    /** Why */
    error: string;
  };
  /** A person took over, or the bot has to be quiet. */
  "bot.paused": {
    /** The id of the bot. Nothing when it was removed */
    bot: string | null;
    /** Its name */
    bot_name: string | null;
    /** The chat */
    chat_id: string;
    /** `person`, `word`, `request`, `chatwoot`, `silence` or `too_many` */
    reason: string;
    /** Until when, in Unix seconds. Nothing when somebody has to wake it */
    until: number | null;
  };
  /** The bot answers again. */
  "bot.resumed": {
    /** The id of the bot. Nothing when it was removed */
    bot: string | null;
    /** Its name */
    bot_name: string | null;
    /** The chat */
    chat_id: string;
    /** Why, such as `time` or `request` */
    reason: string;
  };
  /** A bot began to talk with somebody. */
  "bot.started": {
    /** The id of the bot */
    bot: string;
    /** Its name */
    bot_name: string;
    /** The chat */
    chat_id: string;
    /** The id of this talk */
    conversation: string;
  };
  /** A call was taken, here or on the phone. */
  "call.accept": {
    /** Who did it */
    by: string;
    /** The id for answering, refusing and ending it */
    call_id: string;
    /** Who calls */
    from: string;
    /** The group, for a call in one */
    group_jid?: string;
    /** Why it ended */
    reason?: string;
    /** The kind of phone on the other side */
    remote_platform?: string;
    /** Its version of WhatsApp */
    remote_version?: string;
    /** Their name */
    sender_display_name: string;
    /** Where the call stands: `ringing`, `answered`, `declined`, `missed` or `ended` */
    state: string;
    /** When it happened */
    timestamp: string;
    /** Whether it has a picture */
    video: boolean;
  };
  /** A call that WavePost takes part in has sound. */
  "call.connected": {
    /** The id of the call */
    call_id: string;
    /** `incoming` or `outgoing` */
    direction: string;
    /** The person on the other side */
    peer: string;
    /** Whether it has a picture */
    video: boolean;
  };
  /** A call that WavePost took part in is over. */
  "call.ended": {
    /** The id of the call */
    call_id: string;
    /** `incoming` or `outgoing` */
    direction: string;
    /** The person on the other side */
    peer: string;
    /** Why it ended */
    reason: string;
    /** How long it was */
    seconds: number;
    /** Whether it has a picture */
    video: boolean;
  };
  /** A call was made or taken on the phone itself, and is over. `GET /v1/devices/{device}/calls` lists them all, also those from before the link. */
  "call.logged": {
    /** The id of the call */
    call_id: string;
    /** `incoming` or `outgoing` */
    direction: string;
    /** The person on the other side */
    from: string;
    /** The group, for a call in one */
    group_jid: string | null;
    /** How long it was */
    seconds: number;
    /** Their name */
    sender_display_name: string;
    /** How it ended: `ended`, `declined`, `missed` or `unanswered` */
    state: string;
    /** When it began */
    timestamp: string;
    /** Whether it had a picture */
    video: boolean;
  };
  /** Somebody calls. */
  "call.offer": {
    /** Whether a rule of yours refused it */
    auto_rejected: boolean;
    /** The id for answering, refusing and ending it */
    call_id: string;
    /** Who calls */
    from: string;
    /** The group, for a call in one */
    group_jid?: string;
    /** Why it ended before it rang */
    reason?: string;
    /** The kind of phone on the other side */
    remote_platform?: string;
    /** Its version of WhatsApp */
    remote_version?: string;
    /** Their name */
    sender_display_name: string;
    /** Where the call stands: `ringing`, `answered`, `declined`, `missed` or `ended` */
    state: string;
    /** When it happened */
    timestamp: string;
    /** Whether it has a picture */
    video: boolean;
  };
  /** The recording of a call is ready. */
  "call.recording": {
    /** The call */
    call_id: string;
    /** The file, for `media.get` */
    media_id: string;
    /** How long it is */
    seconds: number;
  };
  /** A call was refused, here or on the phone. */
  "call.reject": {
    /** Who did it */
    by: string;
    /** The id for answering, refusing and ending it */
    call_id: string;
    /** Who calls */
    from: string;
    /** The group, for a call in one */
    group_jid?: string;
    /** Why it ended */
    reason?: string;
    /** The kind of phone on the other side */
    remote_platform?: string;
    /** Its version of WhatsApp */
    remote_version?: string;
    /** Their name */
    sender_display_name: string;
    /** Where the call stands: `ringing`, `answered`, `declined`, `missed` or `ended` */
    state: string;
    /** When it happened */
    timestamp: string;
    /** Whether it has a picture */
    video: boolean;
  };
  /** A call is over. */
  "call.terminate": {
    /** Who did it */
    by: string;
    /** The id for answering, refusing and ending it */
    call_id: string;
    /** Who calls */
    from: string;
    /** The group, for a call in one */
    group_jid?: string;
    /** Why it ended */
    reason?: string;
    /** The kind of phone on the other side */
    remote_platform?: string;
    /** Its version of WhatsApp */
    remote_version?: string;
    /** Their name */
    sender_display_name: string;
    /** Where the call stands: `ringing`, `answered`, `declined`, `missed` or `ended` */
    state: string;
    /** When it happened */
    timestamp: string;
    /** Whether it has a picture */
    video: boolean;
  };
  /** A chat was read, archived, pinned, muted, cleared or deleted, on the phone or here. Only what changed is told. */
  "chat.changed": {
    /** Whether it is archived */
    archived?: boolean;
    /** The names of the fields that changed */
    changes: Array<unknown>;
    /** The chat */
    chat_id: string;
    /** Yes when its messages were removed */
    cleared?: boolean;
    /** Yes when it was deleted */
    deleted?: boolean;
    /** How long new messages stay */
    disappearing_seconds?: number | null;
    /** Until when it is silent, in Unix seconds */
    muted_until?: number | null;
    /** Whether it is pinned */
    pinned?: boolean;
    /** Whether it counts as read */
    read?: boolean;
  };
  /** Somebody writes, records or stopped. */
  "chat_presence": {
    /** The chat */
    chat_id: string;
    /** Who */
    from: string;
    /** Their hidden id */
    from_lid?: string;
    /** Whether the chat is a group */
    is_group: boolean;
    /** `audio` while they record, else empty */
    media: string;
    /** Their name */
    sender_display_name: string;
    /** `composing` or `paused` */
    state: string;
  };
  /** Meta said something about a number on the official API that is no message: a template was approved or refused, the quality of the number changed, somebody asked for no more advertising, or a form went wrong. `data` is Meta's own text. */
  "cloud.news": {
    /** What it is about, by Meta's name, such as `message_template_status_update` */
    about: string;
    /** What Meta said */
    data: string | Record<string, unknown> | null;
  };
  /** Groups came into a community or left it. */
  "community.groups": {
    /** Who did it */
    by: string | null;
    /** The community */
    chat_id: string;
    /** The groups */
    groups: Array<unknown>;
    /** No when they left */
    linked: boolean;
    /** Why they left */
    reason: string | null;
  };
  /** Somebody wrote something new about themselves. */
  "contact.about": {
    /** Who */
    id: string;
    /** Yes when it is empty now */
    removed: boolean;
  };
  /** This number blocked somebody. */
  "contact.blocked": {
    /** Who */
    id: string;
  };
  /** The favourites on the phone changed. */
  "contact.favorites": {
    /** All of them now */
    ids: Array<unknown>;
  };
  /** Somebody moved to a new number and told WhatsApp. */
  "contact.number_changed": {
    /** The new number */
    id: string;
    /** The old one */
    old_id: string;
  };
  /** Somebody wants to hear from you again. Webhooks and the log. */
  "contact.opted_in": {
    /** Who */
    chat_id: string;
  };
  /** Somebody wrote a word such as STOP. Campaigns leave them out from now on. Webhooks and the log. */
  "contact.opted_out": {
    /** Who */
    chat_id: string;
  };
  /** The note about somebody in WhatsApp Business changed. */
  "contact.phone_note": {
    /** Who */
    id: string;
    /** The note now */
    note: string | null;
  };
  /** Somebody has a new picture. */
  "contact.picture": {
    /** Who */
    id: string;
    /** Yes when they have none now */
    removed: boolean;
  };
  /** This number no longer blocks somebody. */
  "contact.unblocked": {
    /** Who */
    id: string;
  };
  /** The number is linked and online. */
  "device.connected": {
    /** The number */
    jid: string;
    /** The name it shows */
    name: string;
  };
  /** A device was made here. It has no number yet. */
  "device.created": Record<string, unknown>;
  /** The connection is gone. */
  "device.disconnected": {
    /** Whether it comes back by itself */
    auto_reconnect: boolean;
    /** The code WhatsApp gave */
    code?: number;
    /** What that means */
    message?: string;
    /** Why */
    reason: string;
  };
  /** Linking did not work. */
  "device.link_failed": {
    /** Why, as a sentence */
    message: string;
    /** Why, as a word for programs */
    reason: string;
    /** What to do now */
    todo: string;
  };
  /** The number is no longer linked and has to scan again. */
  "device.logged_out": {
    /** The code WhatsApp gave */
    code: number;
    /** Why, as a sentence */
    message: string;
    /** Whether it was told while connecting */
    on_connect: boolean;
    /** Why, as a word for programs */
    reason: string;
  };
  /** WhatsApp wants a newer version of its web client. */
  "device.outdated": {
    /** Yes when a newer one was found and is being tried */
    retrying: boolean;
  };
  /** The phone wants a passkey step while linking. */
  "device.passkey": {
    /** The code that both sides show */
    code: string | null;
    /** Why it failed */
    error: string | null;
    /** Which step */
    status: string;
  };
  /** A new code to scan. A webhook gets it only when it asks for it by name, with everything below. The live stream says when the code ends, and `GET /v1/devices/{device}/qr` gives the code. */
  "device.qr": {
    /** The text inside the QR code */
    code?: string;
    /** When it ends, in Unix seconds */
    expires_at: number;
    /** Where to load it as a PNG, without a key */
    picture?: string;
    /** The same picture as a `data:` address */
    png?: string;
  };
  /** Nobody scanned the code in time. A webhook gets it only when it asks for it by name. */
  "device.qr_expired": Record<string, unknown>;
  /** WhatsApp does not let the number start new chats, or lets it again. */
  "device.reachout_timelock": {
    /** Until when */
    ends_at: string | null;
    /** No when it may again */
    is_active: boolean;
    /** The code WhatsApp gave */
    reason: string | null;
  };
  /** The device was removed with everything in it. This one is not in the log of deliveries, because that is gone too. */
  "device.removed": Record<string, unknown>;
  /** A number that heard nothing for long was tried by itself. */
  "device.self_test": {
    /** When, in Unix seconds */
    at: number;
    /** What does not */
    error: string | null;
    /** Whether it works */
    ok: boolean;
    /** Whether it got a new connection */
    reconnected: boolean;
    /** How long the test took */
    took_ms: number;
  };
  /** WhatsApp shut the number out for a while. */
  "device.temporary_ban": {
    /** The code WhatsApp gave */
    code: number;
    /** Until when */
    expires_at: string;
    /** How long */
    expires_in_seconds: number;
    /** What it means */
    reason: string;
  };
  /** A person answered, so the rest of a follow-up stays unsent. A reaction and a vote count as answers too. */
  "follow_up.answered": {
    /** The person */
    chat_id: string;
    /** The follow-up */
    id: string;
    /** How many messages WhatsApp had accepted by then */
    sent: number;
  };
  /** A follow-up ended for a person without an answer. */
  "follow_up.ended": {
    /** The person */
    chat_id: string;
    /** The follow-up */
    id: string;
    /** How many messages WhatsApp accepted */
    sent: number;
    /** `completed` after the last message, `failed` or `opted_out` */
    status: string;
  };
  /** Something about a group changed. Only that is told. */
  "group.info": {
    /** Whether only admins write */
    announce?: boolean;
    /** Who did it */
    changed_by?: string | null;
    /** What changed: `name`, `description`, `picture`, `locked`, `announce`, `join_approval`, `member_add_mode`, `ephemeral`, `invite_link`, `suspended` or `deleted` */
    changes: Array<unknown>;
    /** The group */
    chat_id: string;
    /** The new description */
    description?: string | null;
    /** How long messages stay, in seconds */
    disappearing_timer?: number;
    /** The new invitation. Nothing when the old one only ended */
    invite_link?: string | null;
    /** Whether an admin lets people in */
    join_approval?: boolean;
    /** Whether only admins change its details */
    locked?: boolean;
    /** Who may add people */
    member_add_mode?: string;
    /** The new name */
    name?: string;
    /** Who gave it */
    name_set_by?: string | null;
    /** Why it was deleted */
    reason?: string | null;
    /** Yes when the picture is gone */
    removed?: boolean;
    /** Whether WhatsApp closed the group */
    suspended?: boolean;
  };
  /** This number is in a group it was not in before. */
  "group.joined": {
    /** Who added it */
    by: string | null;
    /** The group */
    chat_id: string;
  };
  /** People came, left or have another role. */
  "group.participants": {
    /** Who did it */
    by?: string | null;
    /** The group */
    chat_id: string;
    /** Who */
    jids: Array<unknown>;
    /** `join`, `leave`, `promote`, `demote`, `request` or `request_withdrawn` */
    type: string;
  };
  /** A part of the old messages could not be read or stored. The rest still comes in. The log says why. */
  "history.failed": Record<string, unknown>;
  /** The phone sent a part of the old messages. */
  "history.received": {
    /** How many chats */
    chats: number;
    /** How many were older than you want */
    left_out: number;
    /** How many messages */
    messages: number;
    /** How far it is, in percent */
    progress: number | null;
  };
  /** A chat got a label or lost it. */
  "label.association": {
    /** The chat */
    chat_id: string;
    /** The label */
    label_id: string;
    /** Whether it has it now */
    labeled: boolean;
  };
  /** A label is new, changed or gone. */
  "label.edit": {
    /** The number of its colour */
    color?: number | null;
    /** Yes when it is gone */
    deleted: boolean;
    /** Whether it is in use */
    is_active?: boolean | null;
    /** Whether it cannot be changed */
    is_immutable?: boolean | null;
    /** The label */
    label_id: string;
    /** Until when it is silent */
    mute_end_time_ms?: number | null;
    /** Its name */
    name?: string | null;
    /** Its place */
    order_index?: number | null;
    /** The id of a label WhatsApp made */
    predefined_id?: string | null;
    /** What kind it is */
    type?: string | null;
  };
  /** A message came in, or somebody wrote one on the phone of this number. With the fields of [who and where](#who-and-where). */
  "message": {
    /** How many pictures and videos follow */
    album?: Record<string, unknown>;
    /** The message that opened the album */
    album_id?: string;
    /** The same for sound */
    audio?: string;
    /** The words: the text, or the caption of a file */
    body: string | null;
    /** Text and buttons */
    buttons?: Record<string, unknown>;
    /** The chat: a person, a group, a channel, or `status@broadcast` for a status */
    chat_id: string;
    /** On an answer of Meta AI, which grows while it is written. No while more words follow, yes when it is whole */
    complete?: boolean;
    /** A card with name, number and vCard */
    contact?: Record<string, unknown>;
    /** Your own fields of this person, such as `city` */
    contact_fields?: Record<string, unknown>;
    /** Several of them */
    contacts_array?: Array<unknown>;
    /** The whole message the way `messages.get` gives it, whatever kind it is */
    content: Record<string, unknown>;
    /** The way into the chat */
    conversion?: Record<string, unknown>;
    /** The same for a document */
    document?: string | Record<string, unknown>;
    /** Seconds until it disappears */
    expiration?: number;
    /** The file itself as `base64`, with `mime`, `name` and `size`, for a webhook with `embed_files_mb`. `error_code` and `error` instead when it could not be put in. In `message.sent` too */
    file?: Record<string, unknown>;
    /** Whether it was forwarded */
    forwarded?: boolean;
    /** How many times */
    forwarding_score?: number;
    /** Who wrote it. Empty when you did */
    from: string;
    /** The hidden id of the same person */
    from_lid?: string;
    /** The name they gave themselves */
    from_name: string;
    /** Their WhatsApp username */
    from_username?: string;
    /** Yes when it stands in the status of the group, not in its chat */
    group_status?: boolean;
    /** The id of the message this event came with */
    id: string;
    /** Where to load the picture with your key. With a caption it is an object of `path` and `caption` */
    image?: string | Record<string, unknown>;
    /** The same, in the words GOWA uses */
    interactive_reply?: Record<string, unknown>;
    /** Whether this number wrote it */
    is_from_me: boolean;
    /** A menu */
    list?: Record<string, unknown>;
    /** Where somebody is who shares it live */
    live_location?: Record<string, unknown>;
    /** Latitude, longitude, name and address */
    location?: Record<string, unknown>;
    /** Type, size, length and hash of the file */
    media_info?: Record<string, unknown>;
    /** The same as `mentions`, when there are any */
    mentioned_jids?: Array<unknown>;
    /** Everybody named with an @ */
    mentions: Array<unknown>;
    /** Those of them with a hidden id */
    mentions_lid: Array<unknown>;
    /** Yes when this number is named */
    mentions_me?: boolean;
    /** The picture this short video belongs to. A live or motion photo comes as two messages */
    motion_of?: string;
    /** Yes for the first message of a chat */
    new_chat?: boolean;
    /** An order with its total */
    order?: Record<string, unknown>;
    /** Question and answers */
    poll?: Record<string, unknown>;
    /** A product of a catalog */
    product?: Record<string, unknown>;
    /** The words of that one */
    quoted_body?: string;
    /** What kind of message that one is, such as `image` */
    quoted_type?: string;
    /** The message as WhatsApp sent it, for a webhook with `embed_raw`. The same JSON that `messages.raw` gives, and missing when that has nothing. `message.sent` has it for a message with a file */
    raw?: Record<string, unknown>;
    /** The ad that led here, with `ctwa_clid` */
    referral?: Record<string, unknown>;
    /** The message it answers */
    replied_to_id: string | null;
    /** Who wrote that one */
    replied_to_sender?: string;
    /** Yes when it answers a status */
    replied_to_status?: boolean;
    /** What somebody picked from a menu or pressed */
    selection?: Record<string, unknown>;
    /** The name from your contacts, else their own name, else the number */
    sender_display_name: string;
    /** The number of a post in a channel */
    server_id?: number;
    /** `phone` when it was written on the phone of this number */
    source?: string;
    /** The same for a sticker */
    sticker?: string;
    /** When it was written */
    timestamp: string;
    /** `text`, `image`, `video`, `voice`, `audio`, `document`, `sticker`, `location`, `contacts`, `poll`, `choice`, `order` and others */
    type: string;
    /** The same for a video */
    video?: string | Record<string, unknown>;
    /** The same for a round video */
    video_note?: string;
    /** Yes when it can be opened once */
    view_once?: boolean;
  };
  /** Somebody got, read or played your messages. */
  "message.ack": {
    /** When */
    at: string;
    /** The chat */
    chat_id: string;
    /** Whose phone says so */
    from: string;
    /** Their hidden id */
    from_lid?: string;
    /** The messages */
    ids: Array<unknown>;
    /** Whether the chat is a group */
    is_group: boolean;
    /** `delivered`, `read` or `played` */
    receipt_type: string;
    /** The same in a sentence */
    receipt_type_description: string;
    /** Their name */
    sender_display_name: string;
  };
  /** Somebody deleted a message on the phone of this number, only for themselves. */
  "message.deleted": {
    /** The chat */
    chat_id: string;
    /** The deleted message */
    deleted_message_id: string;
    /** The same as `original_sender` */
    from: string | null;
    /** Its words */
    original_content: string | null;
    /** Who wrote it */
    original_sender: string | null;
    /** When it was written */
    original_timestamp: string;
    /** Their name */
    sender_display_name: string | null;
    /** When it was deleted */
    timestamp: string;
    /** Whether this number wrote it */
    was_from_me: boolean;
  };
  /** A message has new words. With the fields of [who and where](#who-and-where). */
  "message.edited": {
    /** Its new words */
    body: string | null;
    /** The chat: a person, a group, a channel, or `status@broadcast` for a status */
    chat_id: string;
    /** On an answer of Meta AI, which grows while it is written. No while more words follow, yes when it is whole */
    complete?: boolean;
    /** Your own fields of this person, such as `city` */
    contact_fields?: Record<string, unknown>;
    /** Its new content */
    content: Record<string, unknown>;
    /** Who wrote it. Empty when you did */
    from: string;
    /** The hidden id of the same person */
    from_lid?: string;
    /** The name they gave themselves */
    from_name: string;
    /** Their WhatsApp username */
    from_username?: string;
    /** The id of the message this event came with */
    id: string;
    /** Whether this number wrote it */
    is_from_me: boolean;
    /** No when WavePost never saw that message */
    known?: boolean;
    /** The message that changed */
    original_message_id: string;
    /** The name from your contacts, else their own name, else the number */
    sender_display_name: string;
    /** When it was written */
    timestamp: string;
  };
  /** Somebody said whether they come to an event. With the fields of [who and where](#who-and-where). */
  "message.event_answer": {
    /** `going`, `not_going` or `maybe`, and nothing when it cannot be read */
    answer: string | null;
    /** The chat: a person, a group, a channel, or `status@broadcast` for a status */
    chat_id: string;
    /** Your own fields of this person, such as `city` */
    contact_fields?: Record<string, unknown>;
    /** The event */
    event_message_id: string;
    /** Who wrote it. Empty when you did */
    from: string;
    /** The hidden id of the same person */
    from_lid?: string;
    /** The name they gave themselves */
    from_name: string;
    /** Their WhatsApp username */
    from_username?: string;
    /** The id of the message this event came with */
    id: string;
    /** Whether this number wrote it */
    is_from_me: boolean;
    /** Why the answer cannot be read */
    reason?: string;
    /** The name from your contacts, else their own name, else the number */
    sender_display_name: string;
    /** When it was written */
    timestamp: string;
  };
  /** A message could not be sent and is not tried again. */
  "message.failed": {
    /** Why, in words */
    error: string;
    /** The same as a code */
    error_code: string;
    /** The message */
    id: string;
  };
  /** A key that may not send alone wrote a message, and a person has to let it go. Webhooks and the log. */
  "message.needs_approval": {
    /** Where it wants to go */
    chat: string;
    /** The message */
    id: string;
    /** The name of the key */
    key: string;
    /** The kind of message */
    kind: string;
    /** The words */
    text: string | null;
  };
  /** Somebody pinned a message for everybody or took it down. With the fields of [who and where](#who-and-where). */
  "message.pinned": {
    /** The chat: a person, a group, a channel, or `status@broadcast` for a status */
    chat_id: string;
    /** Your own fields of this person, such as `city` */
    contact_fields?: Record<string, unknown>;
    /** Who wrote it. Empty when you did */
    from: string;
    /** The hidden id of the same person */
    from_lid?: string;
    /** The name they gave themselves */
    from_name: string;
    /** Their WhatsApp username */
    from_username?: string;
    /** The id of the message this event came with */
    id: string;
    /** Whether this number wrote it */
    is_from_me: boolean;
    /** No when it was taken down */
    pinned: boolean;
    /** The message */
    pinned_message_id: string;
    /** The name from your contacts, else their own name, else the number */
    sender_display_name: string;
    /** When it was written */
    timestamp: string;
  };
  /** Somebody voted in a poll or changed the vote. With the fields of [who and where](#who-and-where). */
  "message.poll_vote": {
    /** The same in a sentence */
    body?: string;
    /** The chat: a person, a group, a channel, or `status@broadcast` for a status */
    chat_id: string;
    /** Your own fields of this person, such as `city` */
    contact_fields?: Record<string, unknown>;
    /** Who wrote it. Empty when you did */
    from: string;
    /** The hidden id of the same person */
    from_lid?: string;
    /** The name they gave themselves */
    from_name: string;
    /** Their WhatsApp username */
    from_username?: string;
    /** The id of the message this event came with */
    id: string;
    /** Whether this number wrote it */
    is_from_me: boolean;
    /** What they picked now. Nothing when the vote cannot be read */
    options: Array<unknown> | null;
    /** The question with every answer */
    poll?: Record<string, unknown>;
    /** The poll */
    poll_message_id: string;
    /** Why the vote cannot be read */
    reason?: string;
    /** The name from your contacts, else their own name, else the number */
    sender_display_name: string;
    /** When it was written */
    timestamp: string;
  };
  /** Somebody put an emoji on a message or took it away. With the fields of [who and where](#who-and-where). */
  "message.reaction": {
    /** The chat: a person, a group, a channel, or `status@broadcast` for a status */
    chat_id: string;
    /** Your own fields of this person, such as `city` */
    contact_fields?: Record<string, unknown>;
    /** Who wrote it. Empty when you did */
    from: string;
    /** The hidden id of the same person */
    from_lid?: string;
    /** The name they gave themselves */
    from_name: string;
    /** Their WhatsApp username */
    from_username?: string;
    /** The id of the message this event came with */
    id: string;
    /** Whether this number wrote it */
    is_from_me: boolean;
    /** The message */
    reacted_message_id: string;
    /** The emoji. Empty when it was taken away */
    reaction: string;
    /** The name from your contacts, else their own name, else the number */
    sender_display_name: string;
    /** When it was written */
    timestamp: string;
  };
  /** An agent in Chatwoot wrote something that could not be sent. Webhooks and the log. */
  "message.refused": {
    /** The conversation in Chatwoot */
    conversation: number;
    /** Why, in words */
    error: string;
    /** The same as a code */
    error_code: string;
    /** The message there */
    message: number;
  };
  /** A message was deleted for everybody. With the fields of [who and where](#who-and-where). */
  "message.revoked": {
    /** The chat: a person, a group, a channel, or `status@broadcast` for a status */
    chat_id: string;
    /** Your own fields of this person, such as `city` */
    contact_fields?: Record<string, unknown>;
    /** Who wrote it. Empty when you did */
    from: string;
    /** The hidden id of the same person */
    from_lid?: string;
    /** The name they gave themselves */
    from_name: string;
    /** Their WhatsApp username */
    from_username?: string;
    /** The id of the message this event came with */
    id: string;
    /** Whether this number wrote it */
    is_from_me: boolean;
    /** Its chat */
    revoked_chat: string;
    /** Whether this number had written it */
    revoked_from_me: boolean;
    /** The deleted message */
    revoked_message_id: string;
    /** The name from your contacts, else their own name, else the number */
    sender_display_name: string;
    /** When it was written */
    timestamp: string;
  };
  /** A program or an agent sent a message, and WhatsApp took it. A webhook gets this one only when it asks for it by name. In webhooks and in the log, while the live stream has `message.state` too. */
  "message.sent": {
    /** The words */
    body: string | null;
    /** Where it went */
    chat_id: string;
    /** The whole message */
    content: Record<string, unknown>;
    /** The id of the message */
    id: string;
    /** Always yes */
    is_from_me: boolean;
    /** What you gave with it when you sent it */
    metadata: Record<string, unknown> | null;
    /** The message it answers */
    replied_to_id: string | null;
    /** `api`, `chatwoot` and others */
    source: string;
    /** When it went out */
    timestamp: string;
    /** The kind of message */
    type: string;
    /** The device that carried it, when an important message [went another way](keep-your-number.md) */
    via?: string;
  };
  /** A message got a star or lost it, on the phone or here. */
  "message.starred": {
    /** The chat */
    chat_id: string;
    /** The message */
    id: string;
    /** Whether it has one now */
    starred: boolean;
  };
  /** A message came that could not be opened. When the phone hands over its copy, `message` follows with the same `id`. With the fields of [who and where](#who-and-where). */
  "message.unreadable": {
    /** The chat: a person, a group, a channel, or `status@broadcast` for a status */
    chat_id: string;
    /** Your own fields of this person, such as `city` */
    contact_fields?: Record<string, unknown>;
    /** Who wrote it. Empty when you did */
    from: string;
    /** The hidden id of the same person */
    from_lid?: string;
    /** The name they gave themselves */
    from_name: string;
    /** Their WhatsApp username */
    from_username?: string;
    /** The id of the message this event came with */
    id: string;
    /** Whether this number wrote it */
    is_from_me: boolean;
    /** Why */
    reason: string;
    /** The name from your contacts, else their own name, else the number */
    sender_display_name: string;
    /** When it was written */
    timestamp: string;
  };
  /** Posts in a channel are new, or their reactions changed. */
  "newsletter.message": {
    /** For each post `server_id`, `forwards_count` and `reaction_counts`. A poll has `votes` too: each `option` with its `count`, and `message_id` when the post is stored here */
    messages: Array<unknown>;
    /** The channel */
    newsletter_id: string;
  };
  /** Somebody you watch came online or left. */
  "presence": {
    /** Who */
    from: string;
    /** Their hidden id */
    from_lid?: string;
    /** When they were last here, if they show it */
    last_seen?: string;
    /** `available` or `unavailable` */
    state: string;
  };
}

/** An event of the live stream or of the list. `id` is null when the event is not stored. */
export type Event = {
  [K in keyof Events]: { id: number | null; event: K; device: string; at: number; data: Events[K]; ids?: Array<string> };
}[keyof Events];

/** What a webhook receives. */
export type WebhookEvent = {
  [K in keyof Events]: { event: K; device_id: string; device_jid?: string; timestamp: string; payload: Events[K] };
}[keyof Events];

/** Every operation, in the groups of the API. */
export interface Api {
  blasts: {
    /** End a blast. Nobody else gets it. */
    cancel(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the blast, from the answer to `blasts.create`. */
      id: string;
    }, options?: Options): Promise<Blast>;
    /** Send one message to many people with a pause between them. Only write to people who agreed to it. */
    create(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & NewBlast, options?: Options): Promise<Blast>;
    /** Read how far a blast got. */
    get(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the blast, from the answer to `blasts.create`. */
      id: string;
    }, options?: Options): Promise<Blast>;
    /** List the blasts with how far they got, newest first. */
    list(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** Only blasts in this state. */
      status?: string | null;
    }, options?: Options): Promise<Array<Blast>>;
    /** Pause a blast. */
    pause(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the blast, from the answer to `blasts.create`. */
      id: string;
    }, options?: Options): Promise<Blast>;
    /** Check a list of people and see the first messages, without sending anything. */
    preview(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & NewBlast, options?: Options): Promise<Preview>;
    /** List the people of a blast and what happened to each message. */
    recipients(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the blast, from the answer to `blasts.create`. */
      id: string;
      /** Continue after the `n` of the last one you have. */
      after?: number;
      /** 1 to 1000, 100 when left out. */
      limit?: number | null;
      /** Only people whose message is in this state. */
      status?: string | null;
    }, options?: Options): Promise<Array<Recipient>>;
    /** Continue a paused blast. */
    resume(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the blast, from the answer to `blasts.create`. */
      id: string;
    }, options?: Options): Promise<Blast>;
    /** Send a blast once more to everyone it failed for. Nobody who got it gets it twice. */
    retry(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the blast, from the answer to `blasts.create`. */
      id: string;
    }, options?: Options): Promise<Blast>;
  };
  bots: {
    /** Read where a bot and one chat stand. */
    conversation(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** Who gets a message: a phone number with country code, a username such as `@demo`, or the address of a group or channel. */
      chat: string;
    }, options?: Options): Promise<Talk>;
    /** List the chats that a bot talks in, or is paused in. */
    conversations(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** Only the chats of this bot. */
      bot?: string | null;
      /** Only this chat. The answer is empty when no bot was there. */
      chat?: string | null;
      /** 1 to 500, 100 when left out. The latest come first. */
      limit?: number | null;
      /** `true` gives the chats that wait for a person, `false` those where a bot talks. */
      paused?: boolean | null;
    }, options?: Options): Promise<Array<Talk>>;
    /** Let a program answer the people who write: your own, n8n, Typebot, Dify, Flowise, OpenAI, Langflow, Dialogflow and more. */
    create(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & Wish3, options?: Options): Promise<Bot>;
    /** Remove a bot and its conversations. The messages stay. */
    delete(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the bot, from `bots.list`. */
      id: string;
    }, options?: Options): Promise<Done>;
    /** End a conversation, and a pause with it. The next message starts a new one. */
    end(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** Who gets a message: a phone number with country code, a username such as `@demo`, or the address of a group or channel. */
      chat: string;
    }, options?: Options): Promise<Done>;
    /** Read one bot. */
    get(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the bot, from `bots.list`. */
      id: string;
    }, options?: Options): Promise<Bot>;
    /** List the bots of a device. */
    list(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    }, options?: Options): Promise<Array<Bot>>;
    /** List the models of OpenAI or a service that speaks like it, to choose one for a bot. */
    models(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & Offer, options?: Options): Promise<Array<string>>;
    /** Make the bots of a device quiet in one chat, also in one where no bot talked yet. */
    pause(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** Who gets a message: a phone number with country code, a username such as `@demo`, or the address of a group or channel. */
      chat: string;
    } & {
      /** How long. Until somebody resumes it when left out. */
      minutes?: number | null;
    }, options?: Options): Promise<Talk>;
    /** Let the bot answer in a chat again, from where it was. */
    resume(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** Who gets a message: a phone number with country code, a username such as `@demo`, or the address of a group or channel. */
      chat: string;
    }, options?: Options): Promise<Done>;
    /** Start a bot in a chat without waiting for a message there. It ends a pause and the conversation before. */
    start(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the bot, from `bots.list`. */
      id: string;
    } & {
      /** Who gets a message: a phone number with country code, a username such as `@demo`, or the address of a group or channel. */
      chat: string;
      /** What the bot answers first, as if the person had written it. A flow that greets by itself needs none. */
      text?: string | null;
      /** Your own values for this conversation, such as an order number. */
      variables?: Record<string, unknown>;
    }, options?: Options): Promise<Talk>;
    /** Ask a bot something and read its answer here. Nothing goes to WhatsApp. */
    test(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the bot, from `bots.list`. */
      id: string;
    } & {
      /** Ask also when the bot would leave this message alone because of its words or its hours. */
      anyway?: boolean;
      /** Fields of the bot to try with other values, without saving them. The bot that answers people stays as it is. */
      changes?: {
        chats?: "direct" | "groups" | "everywhere";
        /** How the answers to pick from look in the chat. */
        choices?: "list" | "poll" | "numbers" | "buttons";
        /** Wait until the person wrote nothing for so many seconds, and give the bot everything at once. At most 60. */
        collect_seconds?: number;
        /** Words in an answer of the bot that end the conversation, such as `#end`. The person does not see them. */
        end_mark?: string | null;
        /** A conversation ends when nobody wrote for so many minutes. 1440 when left out, 0 means never. */
        ends_after_minutes?: number;
        /** Never these people and groups. */
        except?: Array<string>;
        /** Where the bot's program reaches this gateway, such as `https://whatsapp.example.com`. With it the bot gets links to the files people send. They work for a day and need no key. */
        gateway_url?: string | null;
        /** Sent when a conversation ends by a word or by silence. */
        goodbye?: string | null;
        /** Opening hours on the clock of a place. */
        hours?: {
          /** 0 or 7 is Sunday, 6 is Saturday. Every day when left out. */
          days?: Array<number>;
          /** Such as `09:00`. */
          from: string;
          /** Turns it around: every time but these hours. For an away message. */
          outside?: boolean;
          /** Such as `Europe/London`. */
          timezone: string;
          /** Such as `17:00`. Earlier than `from` means the next morning. */
          until: string;
        } | null;
        /** Turns voice messages into text before the bot gets them. */
        listen?: {
          /** Never shown again. Left out, the key of the bot counts when both are the same server. */
          key?: string | null;
          /** Such as `id`. Found by itself when left out. */
          language?: string | null;
          /** `whisper-1` when left out. */
          model?: string | null;
          /** A server with `/audio/transcriptions`, such as OpenAI, Groq or your own Whisper. `https://api.openai.com/v1` when left out. */
          url?: string | null;
        } | null;
        match?: "starts_with" | "contains" | "exact" | "pattern";
        /** More answers than this to one chat within an hour look like two robots that talk to each other, and the bot goes quiet there for an hour. 100 when left out, 0 means no limit. */
        most_answers_per_hour?: number;
        name?: string;
        /** What happens when the person does not answer. */
        nudge?: {
          after_minutes?: number;
          /** Given to the bot as if the person had written it, so that a flow goes on. */
          tell_bot?: string | null;
          /** Sent to the person. */
          text?: string | null;
        } | null;
        /** Sent when the bot cannot answer. */
        on_failure?: string | null;
        /** Only these people and groups. */
        only?: Array<string>;
        /** In a group, answer only when somebody mentions this number or replies to it. */
        only_when_named?: boolean;
        /** Stay silent where your side wrote the first message of the last 24 hours. */
        only_when_they_start?: boolean;
        /** When your side writes exactly one of these in a chat, the bot is quiet there until it is resumed. */
        pause_words?: Array<string>;
        paused?: boolean;
        /** Words in an answer of the bot that call a person, such as `#person`. The person does not see them. */
        person_mark?: string | null;
        /** Whoever writes exactly one of these gets a person. The bot is quiet from then on. */
        person_words?: Array<string>;
        /** So long the bot is quiet in a chat after a person of your side wrote there or was called. 60 when left out, 0 means it goes on at once, -1 means until it is resumed. */
        quiet_minutes_after_person?: number;
        /** Give emoji reactions to the bot too. */
        reactions?: boolean;
        /** A new conversation starts no sooner than so many minutes after the last one ended. */
        restart_after_minutes?: number;
        /** When your side writes exactly one of these in a chat, the bot answers there again. */
        resume_words?: Array<string>;
        /** The program that answers. */
        service?: {
          type: "practice";
        } | {
          headers?: Record<string, string>;
          /** Sent as `Authorization: Bearer`. Never shown again. */
          key?: string | null;
          type: "http";
          url: string;
        } | {
          /** The password for basic authentication, or a bearer token when there is no `user`. Never shown again. */
          key?: string | null;
          type: "n8n";
          url: string;
          /** For basic authentication. */
          user?: string | null;
        } | {
          type: "typebot";
          /** The public name of the flow: the last part of its address. */
          typebot: string;
          /** Where the viewer of Typebot is, such as `https://typebot.io` or `https://bot.example.com`. */
          url: string;
        } | {
          app?: "workflow" | "completion" | "chat";
          /** The input of a workflow or completion app that takes the message. `query` when left out. */
          input?: string | null;
          /** The API key of the app. Never shown again. */
          key?: string | null;
          /** The output of a workflow that holds the answer. Its first text when left out. */
          output?: string | null;
          type: "dify";
          /** Such as `https://api.dify.ai/v1`. */
          url: string;
        } | {
          key?: string | null;
          type: "flowise";
          /** The address of the prediction: `https://…/api/v1/prediction/…`. */
          url: string;
        } | {
          api?: "chat" | "responses";
          /** Who the bot is and what it knows. Places such as `{{name}}` are filled in. */
          instructions?: string;
          key?: string | null;
          /** Let the bot hand the chat to a person by itself. */
          may_call_person?: boolean;
          model?: string;
          /** Sent along with each request, such as `{"temperature": 0.3}` or a saved `prompt`. */
          more?: Record<string, unknown>;
          /** How many earlier messages of the conversation it reads each time. 20 when left out. */
          remember?: number | null;
          /** What the bot may ask your programs while it thinks of an answer. */
          tools?: Array<{
            /** When to use it, for the bot. */
            description: string;
            headers?: Record<string, string>;
            /** Letters, digits and `_`, such as `find_order`. */
            name: string;
            /** JSON Schema of what the bot has to fill in. */
            parameters?: Record<string, unknown>;
            /** Gets a POST with what the bot filled in and who is writing. Its answer goes to the bot. */
            url: string;
          }>;
          type: "openai";
          /** `https://api.openai.com/v1` when left out. */
          url?: string | null;
        } | {
          key?: string | null;
          type: "langflow";
          /** The address of the run: `https://…/api/v1/run/…`. */
          url: string;
        } | {
          /** Sent as `x-api-key` and as a bearer token. Never shown again. */
          key?: string | null;
          type: "a2a";
          url: string;
        } | {
          /** For CX: `projects/…/locations/…/agents/…`. Leave it out for ES. */
          agent?: string | null;
          /** The key file of a service account, as text. Never shown again. */
          key?: string | null;
          /** Such as `en` or `id`. `en` when left out. */
          language?: string | null;
          type: "dialogflow";
          /** Another address of the API. */
          url?: string | null;
        } | {
          key?: string | null;
          type: "voiceflow";
          url?: string | null;
          /** `production` when left out. */
          version?: string | null;
        } | {
          type: "botpress";
          /** The webhook address of the Chat integration: `https://chat.botpress.cloud/…`. */
          url: string;
        } | {
          /** The token of the server, when it has one. */
          key?: string | null;
          type: "rasa";
          /** Such as `https://rasa.example.com`. */
          url: string;
        } | {
          /** The secret of the Direct Line channel. Never shown again. */
          key?: string | null;
          type: "direct_line";
          url?: string | null;
        };
        /** Every paragraph becomes its own message. */
        split?: boolean;
        /** Whoever writes exactly one of these ends the conversation. */
        stop_words?: Array<string>;
        /** Show "typing" while the bot thinks. */
        typing?: boolean;
        /** Show "typing" for so many seconds before each message of the answer. At most 30. */
        typing_seconds?: number;
        /** Your own values for the bot, next to what it knows about the person. */
        variables?: Record<string, unknown>;
        /** Words that start it. Empty means every message. Bots with words come before bots without. */
        words?: Array<string>;
      } | null;
      /** From the answer before, to go on with that conversation. */
      conversation?: string | null;
      /** What the person writes. */
      text: string;
      /** Your own values for this conversation. */
      variables?: Record<string, unknown>;
    }, options?: Options): Promise<Tried2>;
    /** Change a bot. Only the fields you send change, and a key you leave out stays. */
    update(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      id: string;
    } & {
      /** Where the bot answers: `direct` for chats with one person, `groups` or `everywhere`. */
      chats?: "direct" | "groups" | "everywhere";
      /** How the answers to pick from look in the chat. */
      choices?: "list" | "poll" | "numbers" | "buttons";
      /** Wait until the person wrote nothing for so many seconds, and give the bot everything at once. At most 60. */
      collect_seconds?: number;
      /** Words in an answer of the bot that end the conversation, such as `#end`. The person does not see them. */
      end_mark?: string | null;
      /** A conversation ends when nobody wrote for so many minutes. 1440 when left out, 0 means never. */
      ends_after_minutes?: number;
      /** Never these people and groups. */
      except?: Array<string>;
      /** Where the bot's program reaches this gateway, such as `https://whatsapp.example.com`. With it the bot gets links to the files people send. They work for a day and need no key. */
      gateway_url?: string | null;
      /** Sent when a conversation ends by a word or by silence. */
      goodbye?: string | null;
      /** Opening hours on the clock of a place. */
      hours?: {
        /** 0 or 7 is Sunday, 6 is Saturday. Every day when left out. */
        days?: Array<number>;
        /** Such as `09:00`. */
        from: string;
        /** Turns it around: every time but these hours. For an away message. */
        outside?: boolean;
        /** Such as `Europe/London`. */
        timezone: string;
        /** Such as `17:00`. Earlier than `from` means the next morning. */
        until: string;
      } | null;
      /** Turns voice messages into text before the bot gets them. */
      listen?: {
        /** Never shown again. Left out, the key of the bot counts when both are the same server. */
        key?: string | null;
        /** Such as `id`. Found by itself when left out. */
        language?: string | null;
        /** `whisper-1` when left out. */
        model?: string | null;
        /** A server with `/audio/transcriptions`, such as OpenAI, Groq or your own Whisper. `https://api.openai.com/v1` when left out. */
        url?: string | null;
      } | null;
      /** `contains` one of the words, is `exact` one of them, `starts_with` one, or fits a `pattern`, a regular expression. */
      match?: "starts_with" | "contains" | "exact" | "pattern";
      /** More answers than this to one chat within an hour look like two robots that talk to each other, and the bot goes quiet there for an hour. 100 when left out, 0 means no limit. */
      most_answers_per_hour?: number;
      /** What you call the bot in lists. Customers do not see it. */
      name?: string;
      /** What happens when the person does not answer. */
      nudge?: {
        after_minutes?: number;
        /** Given to the bot as if the person had written it, so that a flow goes on. */
        tell_bot?: string | null;
        /** Sent to the person. */
        text?: string | null;
      } | null;
      /** Sent when the bot cannot answer. */
      on_failure?: string | null;
      /** Only these people and groups. */
      only?: Array<string>;
      /** In a group, answer only when somebody mentions this number or replies to it. */
      only_when_named?: boolean;
      /** Stay silent where your side wrote the first message of the last 24 hours. */
      only_when_they_start?: boolean;
      /** When your side writes exactly one of these in a chat, the bot is quiet there until it is resumed. */
      pause_words?: Array<string>;
      /** The bot stays and answers nobody. */
      paused?: boolean;
      /** Words in an answer of the bot that call a person, such as `#person`. The person does not see them. */
      person_mark?: string | null;
      /** Whoever writes exactly one of these gets a person. The bot is quiet from then on. */
      person_words?: Array<string>;
      /** So long the bot is quiet in a chat after a person of your side wrote there or was called. 60 when left out, 0 means it goes on at once, -1 means until it is resumed. */
      quiet_minutes_after_person?: number;
      /** Give emoji reactions to the bot too. */
      reactions?: boolean;
      /** A new conversation starts no sooner than so many minutes after the last one ended. */
      restart_after_minutes?: number;
      /** When your side writes exactly one of these in a chat, the bot answers there again. */
      resume_words?: Array<string>;
      /** The program that answers. */
      service?: {
        type: "practice";
      } | {
        headers?: Record<string, string>;
        /** Sent as `Authorization: Bearer`. Never shown again. */
        key?: string | null;
        type: "http";
        url: string;
      } | {
        /** The password for basic authentication, or a bearer token when there is no `user`. Never shown again. */
        key?: string | null;
        type: "n8n";
        url: string;
        /** For basic authentication. */
        user?: string | null;
      } | {
        type: "typebot";
        /** The public name of the flow: the last part of its address. */
        typebot: string;
        /** Where the viewer of Typebot is, such as `https://typebot.io` or `https://bot.example.com`. */
        url: string;
      } | {
        app?: "workflow" | "completion" | "chat";
        /** The input of a workflow or completion app that takes the message. `query` when left out. */
        input?: string | null;
        /** The API key of the app. Never shown again. */
        key?: string | null;
        /** The output of a workflow that holds the answer. Its first text when left out. */
        output?: string | null;
        type: "dify";
        /** Such as `https://api.dify.ai/v1`. */
        url: string;
      } | {
        key?: string | null;
        type: "flowise";
        /** The address of the prediction: `https://…/api/v1/prediction/…`. */
        url: string;
      } | {
        api?: "chat" | "responses";
        /** Who the bot is and what it knows. Places such as `{{name}}` are filled in. */
        instructions?: string;
        key?: string | null;
        /** Let the bot hand the chat to a person by itself. */
        may_call_person?: boolean;
        model?: string;
        /** Sent along with each request, such as `{"temperature": 0.3}` or a saved `prompt`. */
        more?: Record<string, unknown>;
        /** How many earlier messages of the conversation it reads each time. 20 when left out. */
        remember?: number | null;
        /** What the bot may ask your programs while it thinks of an answer. */
        tools?: Array<{
          /** When to use it, for the bot. */
          description: string;
          headers?: Record<string, string>;
          /** Letters, digits and `_`, such as `find_order`. */
          name: string;
          /** JSON Schema of what the bot has to fill in. */
          parameters?: Record<string, unknown>;
          /** Gets a POST with what the bot filled in and who is writing. Its answer goes to the bot. */
          url: string;
        }>;
        type: "openai";
        /** `https://api.openai.com/v1` when left out. */
        url?: string | null;
      } | {
        key?: string | null;
        type: "langflow";
        /** The address of the run: `https://…/api/v1/run/…`. */
        url: string;
      } | {
        /** Sent as `x-api-key` and as a bearer token. Never shown again. */
        key?: string | null;
        type: "a2a";
        url: string;
      } | {
        /** For CX: `projects/…/locations/…/agents/…`. Leave it out for ES. */
        agent?: string | null;
        /** The key file of a service account, as text. Never shown again. */
        key?: string | null;
        /** Such as `en` or `id`. `en` when left out. */
        language?: string | null;
        type: "dialogflow";
        /** Another address of the API. */
        url?: string | null;
      } | {
        key?: string | null;
        type: "voiceflow";
        url?: string | null;
        /** `production` when left out. */
        version?: string | null;
      } | {
        type: "botpress";
        /** The webhook address of the Chat integration: `https://chat.botpress.cloud/…`. */
        url: string;
      } | {
        /** The token of the server, when it has one. */
        key?: string | null;
        type: "rasa";
        /** Such as `https://rasa.example.com`. */
        url: string;
      } | {
        /** The secret of the Direct Line channel. Never shown again. */
        key?: string | null;
        type: "direct_line";
        url?: string | null;
      };
      /** Every paragraph becomes its own message. */
      split?: boolean;
      /** Whoever writes exactly one of these ends the conversation. */
      stop_words?: Array<string>;
      /** Show "typing" while the bot thinks. */
      typing?: boolean;
      /** Show "typing" for so many seconds before each message of the answer. At most 30. */
      typing_seconds?: number;
      /** Your own values for the bot, next to what it knows about the person. */
      variables?: Record<string, unknown>;
      /** Words that start it. Empty means every message. Bots with words come before bots without. */
      words?: Array<string>;
    }, options?: Options): Promise<Bot>;
  };
  business: {
    /** Put products of this number together under one name. */
    addCollection(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & BusinessAddCollection, options?: Options): Promise<CollectionState>;
    /** Add a product to the catalog of this number. The first one makes the catalog too. */
    addProduct(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & BusinessAddProduct, options?: Options): Promise<Product>;
    /** Change the business profile of this number. Only the fields you send change. */
    change(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & BusinessChange, options?: Options): Promise<Done>;
    /** Rename a collection of this number, or put products in and take them out. */
    changeCollection(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the collection, from `business.collections`. */
      collection: string;
    } & {
      /** Ids of products to put in. */
      add?: Array<string>;
      /** The name of the collection, as customers see it. */
      name?: string | null;
      /** Ids of products to take out. */
      remove?: Array<string>;
    }, options?: Options): Promise<CollectionState>;
    /** Change, hide or show a product of this number. Only the fields you send change. */
    changeProduct(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the product, from `business.products`. */
      product: string;
    } & {
      /** Your own number for the product. Customers can see it. */
      code?: string | null;
      /** Three letters, such as `USD` or `EUR`. */
      currency?: string | null;
      /** An empty text takes it away. The same goes for `url` and `code`. */
      description?: string | null;
      /** The product stays and customers do not see it. */
      hidden?: boolean | null;
      /** The new name of the product. */
      name?: string | null;
      /** Takes the place of all present pictures. */
      pictures?: Array<{
        base64?: string | null;
        id?: string | null;
        /** Found from the file itself when left out. */
        mime?: string | null;
        /** The file name people see. */
        name?: string | null;
        url?: string | null;
      }> | null;
      /** 0 takes the price away. */
      price?: number | null;
      /** 0 ends the sale. */
      sale_price?: number | null;
      /** A page about the product. */
      url?: string | null;
    }, options?: Options): Promise<Product>;
    /** List the collections of a business with their products. */
    collections(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      business: string;
      /** Where the next page begins, from the answer before. */
      after?: string | null;
      /** 1 to 100, 20 when left out. */
      limit?: number | null;
      /** How many products of each collection, 1 to 500. 50 when left out. */
      products_limit?: number | null;
    }, options?: Options): Promise<Collections>;
    /** Delete a collection of this number. Its products stay in the catalog. */
    deleteCollection(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the collection, from `business.collections`. */
      collection: string;
    }, options?: Options): Promise<Done>;
    /** Delete a product from the catalog of this number. */
    deleteProduct(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the product, from `business.products`. */
      product: string;
    }, options?: Options): Promise<Done>;
    /** Read the business profile of a contact or of this number. */
    get(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      business: string;
    }, options?: Options): Promise<Business>;
    /** Read what someone ordered. The order message holds the `order` id and the `token`. */
    order(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      business: string;
      /** The id of the order, from the message with it. */
      order: string;
      /** The token of the order, from the same message. */
      token: string;
    }, options?: Options): Promise<Order>;
    /** List the products a business sells on WhatsApp. */
    products(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      business: string;
      /** `next` of the previous page. */
      after?: string | null;
      /** 1 to 100, 20 when left out. */
      limit?: number | null;
    }, options?: Options): Promise<Products>;
    /** Remove the cover photo of the business profile, named by the id that WhatsApp gave it. */
    removeCover(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id that WhatsApp gave the photo. */
      photo: string;
    }, options?: Options): Promise<Done>;
  };
  calls: {
    /** Answer a call that is ringing. */
    answer(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the call, from the event `call` or from `calls.start`. */
      call: string;
    } & {
      /** Hang up when the file is over. */
      hang_up_after?: boolean;
      /** A sound file to play, at most 10 minutes. */
      play?: {
        base64?: string | null;
        id?: string | null;
        /** Found from the file itself when left out. */
        mime?: string | null;
        /** The file name people see. */
        name?: string | null;
        url?: string | null;
      } | null;
      /** Record both sides. Set it only when everyone on the call agreed. */
      record_with_consent?: boolean;
      /** Words to speak instead of a file. They need a speech server in the settings. */
      say?: string | null;
      /** What the other side hears from the first second. */
      sound?: "silence" | "tone" | "client";
      /** Pictures need a client on both sockets, so `sound` must be `client`. */
      video?: boolean;
      /** The voice for `say`, one of `speech.voices`. */
      voice?: string | null;
    }, options?: Options): Promise<LiveCall>;
    /** Read the call this device is in, or was in last. */
    current(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    }, options?: Options): Promise<Current>;
    /** Delete the recording of a call. */
    deleteRecording(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the call, from the event `call` or from `calls.start`. */
      call: string;
    }, options?: Options): Promise<Done>;
    /** Read one call and how it ended. */
    get(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the call, from the event `call` or from `calls.start`. */
      call: string;
    }, options?: Options): Promise<Call>;
    /** End a call, or stop calling before it is answered. */
    hangUp(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the call, from the event `call` or from `calls.start`. */
      call: string;
    }, options?: Options): Promise<Done>;
    /** Make a link that starts a call for whoever opens it. */
    link(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & CallLink, options?: Options): Promise<Link>;
    /** List the calls this number got and made, newest first. */
    list(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** Only calls from this person or in this group. */
      chat?: string | null;
      /** Only calls that came in, or only those that went out. */
      direction?: "incoming" | "outgoing" | null;
      /** 1 to 500, 50 when left out. */
      limit?: number | null;
      /** How many to leave out from the beginning, for the next page. */
      offset?: number;
    }, options?: Options): Promise<Calls>;
    /** Mute or unmute your side of a call. */
    mute(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the call, from the event `call` or from `calls.start`. */
      call: string;
    } & {
      /** Whether the other side hears nothing from here. */
      muted: boolean;
    }, options?: Options): Promise<LiveCall>;
    /** Play a sound file into a call, or speak words into it. */
    play(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the call, from the event `call` or from `calls.start`. */
      call: string;
    } & {
      /** At most 10 minutes. It plays instead of the microphone. Give this or `say`. */
      file?: {
        base64?: string | null;
        id?: string | null;
        /** Found from the file itself when left out. */
        mime?: string | null;
        /** The file name people see. */
        name?: string | null;
        url?: string | null;
      } | null;
      /** Hang up when the file is over. */
      hang_up_after?: boolean;
      /** Words to speak instead of a file. They need a speech server in the settings. */
      say?: string | null;
      /** The voice for `say`, one of `speech.voices`. */
      voice?: string | null;
    }, options?: Options): Promise<LiveCall>;
    /** Record both sides of a call as a stereo WAV file, your side left. */
    record(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the call, from the event `call` or from `calls.start`. */
      call: string;
    } & {
      /** True when everyone on the call agreed to the recording. */
      consent: boolean;
    }, options?: Options): Promise<LiveCall>;
    /** Download the recording of a call. */
    recording(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the call, from the event `call` or from `calls.start`. */
      call: string;
    }, options?: Options): Promise<Response>;
    /** Decline a call that is ringing. */
    reject(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the call, from the event `call` or from `calls.start`. */
      call: string;
    }, options?: Options): Promise<Call>;
    /** Call someone. It can play a file or speak words and hang up, or carry the voice of a connected client. */
    start(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & Start, options?: Options): Promise<LiveCall>;
    /** Stop the file that plays in a call. */
    stopPlaying(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the call, from the event `call` or from `calls.start`. */
      call: string;
    }, options?: Options): Promise<LiveCall>;
    /** Finish a recording and go on with the call. */
    stopRecording(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the call, from the event `call` or from `calls.start`. */
      call: string;
    }, options?: Options): Promise<LiveCall>;
    /** Write down what was said in a recorded call, each side for itself. */
    words(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the call, from the event `call` or from `calls.start`. */
      call: string;
    } & {
      /** The language that is spoken, such as `id`. Found by itself when left out. */
      language?: string | null;
    }, options?: Options): Promise<CallWords>;
  };
  channels: {
    /** Read how many admins a channel has, and how this number shows itself as one of them. */
    admins(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      channel: string;
    }, options?: Options): Promise<ChannelTeam>;
    /** Accept an invitation to become an admin of a channel. */
    becomeAdmin(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      channel: string;
    }, options?: Options): Promise<Done>;
    /** List the countries that channels can be searched in. */
    countries(input?: Record<string, never>, options?: Options): Promise<Array<Country>>;
    /** Read how the views and reactions of a channel's messages changed. */
    counts(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      channel: string;
      /** Only messages after this `server_id`. */
      after: number;
      /** 1 to 100, 50 when left out. */
      limit?: number | null;
      /** Only changes since this time, in Unix seconds. */
      since?: number | null;
    }, options?: Options): Promise<Array<ChannelMessage>>;
    /** Create a channel. */
    create(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & ChannelCreate, options?: Options): Promise<Channel>;
    /** Delete a channel for everyone. */
    delete(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      channel: string;
    }, options?: Options): Promise<Done>;
    /** Take the admin role from a person in a channel. */
    demote(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      channel: string;
    } & {
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      user: string;
    }, options?: Options): Promise<Done>;
    /** Find public channels by words, or browse them. */
    directory(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** `next` of the previous page. */
      after?: string | null;
      /** Only channels about these things. */
      categories?: Array<"business" | "entertainment" | "lifestyle" | "news" | "organizations" | "people" | "sports">;
      /** Two letters each, such as ID or US. Only for browsing. */
      countries?: Array<string>;
      /** 1 to 100, 50 when left out. */
      limit?: number | null;
      /** Words to search for. Without them the channels of `view` are listed. */
      query?: string | null;
      /** Which public channels to show. */
      view?: "recommended" | "trending" | "popular" | "new" | "featured";
    }, options?: Options): Promise<Directory>;
    /** Download the file of a message in a channel. */
    file(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      channel: string;
      /** The number of the post in its channel, from `channels.messages`. */
      server_id: number;
    }, options?: Options): Promise<Response>;
    /** Follow a channel. */
    follow(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      channel: string;
    }, options?: Options): Promise<Channel>;
    /** List the followers of a channel this number runs. */
    followers(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      channel: string;
      /** 1 to 1000, 100 when left out. */
      limit?: number | null;
    }, options?: Options): Promise<Array<Follower>>;
    /** Read one channel. */
    get(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      channel: string;
    }, options?: Options): Promise<Channel>;
    /** Allow a person to become an admin of a channel. Send them the answer with `messages.send_channel_admin_invite`. */
    inviteAdmin(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      channel: string;
    } & {
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      user: string;
    }, options?: Options): Promise<AdminInvite>;
    /** List the channels this number follows or owns. */
    list(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    }, options?: Options): Promise<Array<Channel>>;
    /** Follow the views and reactions of a channel live, until you stop it. */
    live(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      channel: string;
    }, options?: Options): Promise<LiveChannel>;
    /** List the channels that are followed live. */
    liveList(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    }, options?: Options): Promise<Array<LiveChannel>>;
    /** Stop following a channel live. */
    liveStop(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      channel: string;
    }, options?: Options): Promise<Done>;
    /** Read the messages of a channel, newest first. */
    messages(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      channel: string;
      /** Only messages before this `server_id`. */
      before?: number | null;
      /** 1 to 100, 50 when left out. */
      limit?: number | null;
    }, options?: Options): Promise<Array<ChannelMessage>>;
    /** Turn notifications of a channel off. */
    mute(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      channel: string;
    }, options?: Options): Promise<Done>;
    /** Look at a channel behind a link without following it. */
    preview(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The link of the channel, or the code at its end. */
      invite: string;
    }, options?: Options): Promise<Channel>;
    /** React to a message in a channel. An empty emoji takes the reaction back. */
    react(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      channel: string;
      /** The number of the post in its channel, from `channels.messages`. */
      server_id: number;
    } & {
      /** One emoji. Empty takes your reaction back. */
      emoji?: string;
    }, options?: Options): Promise<Done>;
    /** Remove the picture of a channel. */
    removePicture(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      channel: string;
    }, options?: Options): Promise<Channel>;
    /** Count posts of a channel as seen by this number. */
    seen(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      channel: string;
    } & {
      /** The `server_id` of each post. */
      posts: Array<number>;
    }, options?: Options): Promise<Done>;
    /** Change the picture of a channel. */
    setPicture(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      channel: string;
    } & {
      /** A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself. */
      picture: {
        base64?: string | null;
        id?: string | null;
        /** Found from the file itself when left out. */
        mime?: string | null;
        /** The file name people see. */
        name?: string | null;
        url?: string | null;
      };
    }, options?: Options): Promise<Channel>;
    /** Give a channel to one of its admins. */
    transfer(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      channel: string;
    } & {
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      user: string;
    }, options?: Options): Promise<Done>;
    /** Stop following a channel. */
    unfollow(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      channel: string;
    }, options?: Options): Promise<Done>;
    /** Take back such an invitation. */
    uninviteAdmin(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      channel: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      user: string;
    }, options?: Options): Promise<Done>;
    /** Turn notifications of a channel on. */
    unmute(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      channel: string;
    }, options?: Options): Promise<Done>;
    /** Change the name or description of a channel. */
    update(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      channel: string;
    } & {
      /** What the channel is about. */
      description?: string | null;
      /** The name of the channel. */
      name?: string | null;
    }, options?: Options): Promise<Channel>;
  };
  chats: {
    /** Archive a chat. */
    archive(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      chat: string;
    }, options?: Options): Promise<Done>;
    /** Archive, clear, delete or mark as read all chats, or those that fit. One call works for at most 20 seconds, and `next` says where the next one goes on. */
    changeAll(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & AllChats, options?: Options): Promise<AllChanged>;
    /** Remove the messages of a chat on all devices of this number. */
    clear(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      chat: string;
    } & {
      /** The files stay on the phone. Only the messages go. */
      keep_media?: boolean;
      /** Starred messages stay. */
      keep_starred?: boolean;
    }, options?: Options): Promise<Done>;
    /** Delete a chat on all devices of this number. */
    delete(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      chat: string;
      /** The files stay on the phone. Only the messages go. */
      keep_media?: boolean;
    }, options?: Options): Promise<Done>;
    /** Set how long messages in a chat stay. 0 keeps them. */
    disappearing(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      chat: string;
    } & {
      /** How long new messages stay, such as 86400 for a day. 0 turns it off. */
      seconds: number;
    }, options?: Options): Promise<Done>;
    /** Read one chat. */
    get(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      chat: string;
    }, options?: Options): Promise<Chat>;
    /** List the chats with their newest message and the number of unread ones. */
    list(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** Only archived chats, or only chats that are not archived. All chats when left out. */
      archived?: boolean | null;
      /** Only chats with a person, only groups or only channels. */
      kind?: "person" | "group" | "channel" | "list" | null;
      /** Only chats with this label, by its id or its name. */
      label?: string | null;
      /** 1 to 500, 50 when left out. */
      limit?: number | null;
      /** Only muted chats, or only chats that make a sound. */
      muted?: boolean | null;
      /** How many to leave out from the beginning, for the next page. */
      offset?: number;
      /** Also give the address of the picture of each chat. One that is not known yet is there the next time. */
      pictures?: boolean;
      /** Only pinned chats, or only chats that are not pinned. */
      pinned?: boolean | null;
      /** Part of the name or the number. */
      query?: string | null;
      /** Only chats with a person who wrote last. An answer from the phone, a bot or your program counts, a blast does not. */
      unanswered?: boolean;
      /** Only chats with unread messages. */
      unread?: boolean;
      /** Only chats with pictures, videos, sounds, documents or stickers. */
      with_files?: boolean;
    }, options?: Options): Promise<Chats>;
    /** Ask the phone for older messages of a chat. They arrive within seconds, with a `history.received` event. */
    loadHistory(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      chat: string;
    } & {
      /** How many older messages to ask for, 1 to 500. 50 when left out. */
      count?: number | null;
    }, options?: Options): Promise<Done>;
    /** Move a chat to the locked chats. */
    lock(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      chat: string;
    }, options?: Options): Promise<Done>;
    /** Mute a chat, for ever or for a number of seconds. */
    mute(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      chat: string;
    } & {
      /** How long. Without it the chat stays muted until you change it. */
      seconds?: number | null;
    }, options?: Options): Promise<Done>;
    /** Pin a chat to the top. */
    pin(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      chat: string;
    }, options?: Options): Promise<Done>;
    /** Mark a chat as read. Read receipts are a separate operation, `messages.read`. */
    read(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      chat: string;
    }, options?: Options): Promise<Done>;
    /** Show that this number is typing or recording in a chat. */
    typing(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      chat: string;
    } & {
      /** Keep showing it this long, at most 600. The next message to this chat, or `stopped`, ends it. Without this WhatsApp takes it away after some twenty seconds. */
      seconds?: number | null;
      /** What the other side sees: `typing`, `recording` or `stopped`. */
      state: "typing" | "recording" | "stopped";
    }, options?: Options): Promise<Done>;
    /** Take a chat out of the archive. */
    unarchive(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      chat: string;
    }, options?: Options): Promise<Done>;
    /** Take a chat out of the locked chats. */
    unlock(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      chat: string;
    }, options?: Options): Promise<Done>;
    /** Unmute a chat. */
    unmute(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      chat: string;
    }, options?: Options): Promise<Done>;
    /** Unpin a chat. */
    unpin(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      chat: string;
    }, options?: Options): Promise<Done>;
    /** Mark a chat as unread. */
    unread(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      chat: string;
    }, options?: Options): Promise<Done>;
  };
  chatwoot: {
    /** Bring the messages of the last days to Chatwoot. Messages that are there already are left alone. It goes on after the answer. */
    bringHistory(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & History, options?: Options): Promise<Progress>;
    /** Connect a device to Chatwoot, or change the connection. Give url, account_id, token and gateway, and an inbox is made. Only the fields you send change. A new url clears the token. */
    connect(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & {
      /** The number in the address of Chatwoot, after `/accounts/`. */
      account_id?: number;
      /** Also show what your programs send over the API. Each person they write to gets a conversation. */
      api_messages?: boolean;
      /** Where Chatwoot reaches this gateway, such as `https://whatsapp.example.com`. */
      gateway?: string | null;
      /** The inbox to use. Left out, one is made. */
      inbox_id?: number | null;
      /** The name of an inbox that is made. */
      inbox_name?: string | null;
      /** Leave a message on WhatsApp when an agent deletes it in Chatwoot. */
      keep_deleted?: boolean;
      /** Leave a chat unread on WhatsApp when an agent answers it. */
      keep_unread?: boolean;
      /** The language of what the gateway itself writes to the agents: `en`, `id`, `pt` or `es`. */
      language?: Language;
      /** When the number is no longer linked, tell the agent who answers a link that links it again. Whoever reads that conversation in Chatwoot can use it, once. The browser of an agent has to reach `gateway` for it. */
      link_page?: boolean;
      /** Start a new conversation when the last one is resolved. Otherwise that one opens again. */
      new_conversation?: boolean;
      /** Send links without a preview. */
      no_previews?: boolean;
      /** Nothing goes to Chatwoot or comes from it until you turn this off. */
      paused?: boolean;
      /** New conversations wait as pending, for a bot to look at them first. */
      pending?: boolean;
      /** Show what is written on the phone as a private note, and not as an answer. */
      phone_as_note?: boolean;
      /** Proves that a request comes from Chatwoot. Taken from the inbox when you leave it out. Never shown again. */
      secret?: string | null;
      /** Write the name of the agent above each answer. */
      sign?: boolean;
      /** Chats that stay out of Chatwoot. */
      skip_chats?: Array<Address>;
      /** Groups stay out of Chatwoot. */
      skip_groups?: boolean;
      /** Point the inbox here, also when it sends its messages to another address now. */
      take_over?: boolean;
      /** The access token of an administrator, from the profile settings of Chatwoot. Never shown again. */
      token?: string | null;
      /** Where Chatwoot is, such as `https://chat.example.com`. */
      url?: string;
    }, options?: Options): Promise<Connection>;
    /** Disconnect a device from Chatwoot. The inbox and its conversations stay there. */
    disconnect(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    }, options?: Options): Promise<Done>;
    /** Read how a device is connected to Chatwoot. */
    get(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    }, options?: Options): Promise<Connection>;
    /** Read how far the messages from before are. */
    history(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    }, options?: Options): Promise<Progress>;
    /** List the devices that are connected to Chatwoot. */
    list(input?: Record<string, never>, options?: Options): Promise<Array<Connection>>;
  };
  cloud: {
    /** Read what Meta counted for the official account: messages, conversations, costs or templates. */
    analytics(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** What to count: messages, conversations or templates. */
      about: "messages" | "conversations" | "pricing" | "templates";
      /** Unix time in seconds. */
      end: number;
      /** `DAY` when left out. Messages also know `HALF_HOUR` and `MONTH`, the others `HALF_HOUR`, `DAILY` and `MONTHLY`. */
      granularity?: string | null;
      /** Unix time in seconds. */
      start: number;
      /** Meta's ids of the templates to count, at most 10. */
      templates?: Array<string>;
    }, options?: Options): Promise<unknown>;
    /** Change the name, the categories or the endpoint of a form. */
    changeFlow(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** Meta's id of the flow, from `cloud.flows`. */
      flow: string;
    } & {
      /** The new kinds of the flow, such as `SIGN_UP` or `SURVEY`. */
      categories?: Array<string> | null;
      /** Where phones ask for the next screen. */
      endpoint_uri?: string | null;
      /** The new name of the flow. */
      name?: string | null;
    }, options?: Options): Promise<Done>;
    /** Change the text behind a QR code. What is printed already goes on working. */
    changeQrCode(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The code, from `cloud.qr_codes`. */
      code: string;
    } & {
      /** The new text. The printed code goes on working. */
      text: string;
    }, options?: Options): Promise<CloudQrCode>;
    /** Show or hide the catalog and the cart of an official number. */
    changeShop(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & ChangeShop, options?: Options): Promise<Done>;
    /** Change a message template at Meta. It has to be approved again. */
    changeTemplate(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** Meta's id of the template, from `cloud.templates`. */
      template: string;
    } & {
      /** `MARKETING`, `UTILITY` or `AUTHENTICATION`. */
      category?: string | null;
      /** All its parts, also those that stay the same. */
      components?: Array<unknown> | null;
    }, options?: Options): Promise<Done>;
    /** Put a device on the official WhatsApp API of Meta in place of a linked phone. Sending, webhooks, bots and Chatwoot stay the same. */
    connect(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & CloudWish, options?: Options): Promise<CloudAccount>;
    /** Copy forms from another official account of the same business into this one. */
    copyFlows(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & CopyFlows, options?: Options): Promise<unknown>;
    /** Make a new form, empty, with its screens, or as a copy of another one. */
    createFlow(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & NewFlow, options?: Options): Promise<CloudMade>;
    /** Make a QR code and a link that open a chat with an official number, with a text already written. */
    createQrCode(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & NewCode, options?: Options): Promise<CloudQrCode>;
    /** Hand a new message template to Meta for approval. The event `cloud.news` tells the outcome. */
    createTemplate(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & NewCloudTemplate, options?: Options): Promise<CloudMade>;
    /** Delete a form that was never published. */
    deleteFlow(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** Meta's id of the flow, from `cloud.flows`. */
      flow: string;
    }, options?: Options): Promise<Done>;
    /** Delete a file at Meta before its 30 days are over. */
    deleteMedia(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** Meta's id of the file. */
      media: string;
    }, options?: Options): Promise<Done>;
    /** Delete a QR code of an official number. The printed code stops working. */
    deleteQrCode(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The code, from `cloud.qr_codes`. */
      code: string;
    }, options?: Options): Promise<Done>;
    /** Delete a message template at Meta, in one language or in all. */
    deleteTemplate(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The name of the template. It goes in every language, unless you name one with `template`. */
      name: string;
      /** Meta's id of the one language to delete. */
      template?: string | null;
    }, options?: Options): Promise<Done>;
    /** Take the number off the official API at Meta, to use it in the WhatsApp app again. */
    deregister(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    }, options?: Options): Promise<Done>;
    /** Take a device off the official API. Its chats stay, and it can be linked to a phone afterwards. */
    disconnect(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    }, options?: Options): Promise<Done>;
    /** Read one form, what is wrong with it, and a link that shows it in a browser. */
    flow(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** Meta's id of the flow, from `cloud.flows`. */
      flow: string;
    }, options?: Options): Promise<CloudFlow>;
    /** Read the address where phones ask for the next screen of a form, and whether Meta has the key for it. */
    flowEndpoint(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    }, options?: Options): Promise<FlowEndpoint>;
    /** Read the screens of a form, in Meta's Flow JSON. */
    flowJson(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** Meta's id of the flow, from `cloud.flows`. */
      flow: string;
    }, options?: Options): Promise<unknown>;
    /** Read how the endpoint of a form does: requests, errors and how long an answer takes. */
    flowMetrics(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** Meta's id of the flow, from `cloud.flows`. */
      flow: string;
      /** `DAY` when left out, or `HOUR` or `LIFETIME`. */
      granularity?: string | null;
      /** Which figure to read. */
      metric: "request_count" | "request_error" | "request_error_rate" | "request_latency_seconds_ceil" | "availability";
      /** The first day, as `2026-12-01`. */
      since: string;
      /** The last day, as `2026-12-31`. */
      until: string;
    }, options?: Options): Promise<unknown>;
    /** List the forms (WhatsApp Flows) of the official account. */
    flows(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** Goes on after an earlier page. */
      after?: string | null;
      /** At most this many, 100 when left out. */
      limit?: number | null;
    }, options?: Options): Promise<CloudFlowPage>;
    /** Read the official account of a device: the number as Meta sees it, its quality, and what is still to be done. */
    get(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    }, options?: Options): Promise<CloudAccount>;
    /** Ask Meta's API anything else with the token of a device: users, credit lines, business details, and what is new there. */
    graph(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & AnyGraph, options?: Options): Promise<unknown>;
    /** Read what Meta knows about a file it keeps. */
    media(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** Meta's id of the file. */
      media: string;
    }, options?: Options): Promise<CloudMedia>;
    /** Download a file that Meta keeps. The files of messages are here already. */
    mediaFile(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** Meta's id of the file. */
      media: string;
    }, options?: Options): Promise<Response>;
    /** List all phone numbers of the official account. */
    numbers(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** Goes on after an earlier page. */
      after?: string | null;
      /** At most this many, 100 when left out. */
      limit?: number | null;
    }, options?: Options): Promise<CloudNumberPage>;
    /** Publish a form, so that it can be sent. Its screens cannot be changed afterwards. */
    publishFlow(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** Meta's id of the flow, from `cloud.flows`. */
      flow: string;
    }, options?: Options): Promise<Done>;
    /** Read one QR code of an official number. */
    qrCode(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The code, from `cloud.qr_codes`. */
      code: string;
    }, options?: Options): Promise<CloudQrCode>;
    /** List the QR codes of an official number that open a chat with a text already written. */
    qrCodes(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** Goes on after an earlier page. */
      after?: string | null;
      /** At most this many, 100 when left out. */
      limit?: number | null;
    }, options?: Options): Promise<CloudQrCodePage>;
    /** Register the number for the official API, or once more after it was moved. Without this, it cannot send. */
    register(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & Pin, options?: Options): Promise<Done>;
    /** Let Meta send a code to the number, by SMS or by voice, to prove that it is yours. */
    requestCode(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & RequestCode, options?: Options): Promise<Done>;
    /** Retire a published form for good. Forms that were sent already cannot be opened any more. */
    retireFlow(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** Meta's id of the flow, from `cloud.flows`. */
      flow: string;
    }, options?: Options): Promise<Done>;
    /** Let WavePost open the sealed questions of forms and ask your own address for the next screen. It makes the key and gives it to Meta. */
    setFlowEndpoint(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & FlowEndpointWish, options?: Options): Promise<FlowEndpoint>;
    /** Replace the screens of a form that is not published. The answer lists what is wrong with them. */
    setFlowJson(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** Meta's id of the flow, from `cloud.flows`. */
      flow: string;
    } & {
      /** All its screens, in Meta's Flow JSON. */
      json: unknown;
    }, options?: Options): Promise<CloudMade>;
    /** Set the PIN that Meta asks for when this number is registered again. */
    setPin(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & Pin, options?: Options): Promise<Done>;
    /** Read whether people see the catalog and the cart of an official number. */
    shop(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    }, options?: Options): Promise<CloudShop>;
    /** Turn the code of Meta's sign-up window (Embedded Signup) into a token for `cloud.connect`. */
    signUp(input: SignUp, options?: Options): Promise<CloudToken>;
    /** Read one message template at Meta. */
    template(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** Meta's id of the template, from `cloud.templates`. */
      template: string;
    }, options?: Options): Promise<CloudTemplate>;
    /** List the message templates at Meta and whether they are approved. */
    templates(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** Goes on after an earlier page. */
      after?: string | null;
      /** `MARKETING`, `UTILITY` or `AUTHENTICATION`. */
      category?: string | null;
      /** Such as `id` or `en_US`. */
      language?: string | null;
      /** At most this many, 100 when left out. */
      limit?: number | null;
      /** Only the templates of this name. */
      name?: string | null;
      /** Such as `APPROVED`, `PENDING` or `REJECTED`. */
      status?: string | null;
    }, options?: Options): Promise<CloudTemplatePage>;
    /** Ask Meta what the token of a device may do and until when it works. */
    token(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    }, options?: Options): Promise<unknown>;
    /** Put a file with Meta for 30 days, to name it in a template by its id. Other messages upload their files by themselves. */
    uploadMedia(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & NewFile, options?: Options): Promise<CloudMedia>;
    /** Prove that the number is yours with the code that came by SMS or by voice. */
    verifyCode(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & VerifyCode, options?: Options): Promise<Done>;
  };
  codes: {
    /** Ask whether a person typed the right login code. It works once, and five wrong tries end it. */
    check(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & TryCode, options?: Options): Promise<CodeChecked>;
    /** Send a login code. WavePost makes it, and your app never has to keep it. */
    send(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & NewLoginCode, options?: Options): Promise<CodeSent>;
  };
  communities: {
    /** Add people to a community. They land in its announcement group. */
    add(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      community: string;
    } & {
      /** The people it is about: phone numbers or ids. */
      participants: Array<string>;
    }, options?: Options): Promise<Array<Change>>;
    /** Close a community. Its groups stay. */
    close(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      community: string;
    }, options?: Options): Promise<Done>;
    /** Create a community. */
    create(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & CommunityCreate, options?: Options): Promise<Group>;
    /** Take the admin rights of a community from people. */
    demote(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      community: string;
    } & {
      /** The people it is about: phone numbers or ids. */
      participants: Array<string>;
    }, options?: Options): Promise<Array<Change>>;
    /** List the groups of a community. */
    groups(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      community: string;
    }, options?: Options): Promise<Array<Group>>;
    /** Join a group of a community this number is in. */
    joinGroup(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      community: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      group: string;
    }, options?: Options): Promise<Group>;
    /** Move existing groups into a community. */
    link(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      community: string;
    } & {
      /** The ids of the groups. */
      groups: Array<string>;
    }, options?: Options): Promise<Linked>;
    /** List the communities this number is in. */
    list(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    }, options?: Options): Promise<Array<Group>>;
    /** List everyone in the groups of a community. */
    participants(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      community: string;
    }, options?: Options): Promise<Array<Participant>>;
    /** Make people admins of a community. */
    promote(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      community: string;
    } & {
      /** The people it is about: phone numbers or ids. */
      participants: Array<string>;
    }, options?: Options): Promise<Array<Change>>;
    /** Remove people from a community and all its groups. */
    remove(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      community: string;
    } & {
      /** The people it is about: phone numbers or ids. */
      participants: Array<string>;
    }, options?: Options): Promise<Array<Change>>;
    /** Take groups out of a community. */
    unlink(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      community: string;
    } & {
      /** The ids of the groups. */
      groups: Array<string>;
      /** Also remove people who are in none of the other groups. */
      remove_orphans?: boolean;
    }, options?: Options): Promise<Linked>;
  };
  contacts: {
    /** Block a person. */
    block(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      contact: string;
    }, options?: Options): Promise<Done>;
    /** List the blocked people. */
    blocked(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    }, options?: Options): Promise<Array<Blocked>>;
    /** Find a person by WhatsApp username. */
    byUsername(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The WhatsApp username, with or without `@`. */
      username: string;
      /** The key some people ask for before a stranger may write to them. */
      key?: string | null;
    }, options?: Options): Promise<Found2>;
    /** Check which numbers are on WhatsApp. */
    check(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & ContactCheck, options?: Options): Promise<Array<Checked2>>;
    /** Erase everything stored here about a person, also in the search index and in the log of your webhooks. Their wish to get no bulk messages stays, and so does what is on phones. */
    erase(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      contact: string;
    }, options?: Options): Promise<Erased>;
    /** Everything stored about a person: messages, reactions, votes and calls. For somebody who asks for their data. */
    export(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      contact: string;
      /** `next` of the answer before this one. */
      before?: number | null;
      /** Messages in one answer, at most 1000. */
      limit?: number | null;
    }, options?: Options): Promise<Dossier>;
    /** Read what is stored about a person. `contacts.info` asks WhatsApp instead. */
    get(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      contact: string;
    }, options?: Options): Promise<Contact>;
    /** Read what WhatsApp shows about a person: about text, business name and devices. */
    info(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      contact: string;
    }, options?: Options): Promise<PersonAnswer>;
    /** List the people this device knows by name, from the phone's address book and from chats. */
    list(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** Only people this number blocked, or only people it did not block. */
      blocked?: boolean | null;
      /** Only people with this own field, as `name=value`, such as `city=Lisbon`. */
      field?: string | null;
      /** 1 to 1000, 100 when left out. */
      limit?: number | null;
      /** How many to leave out from the beginning, for the next page. */
      offset?: number;
      /** Part of a name, a username, a number or a hidden id. */
      query?: string | null;
      /** Only people in the address book of the phone, or only people who are not in it. */
      saved?: boolean | null;
    }, options?: Options): Promise<Contacts>;
    /** Hide the statuses of a person. */
    muteStatus(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      contact: string;
    }, options?: Options): Promise<Done>;
    /** Read the address of a person's profile picture. */
    picture(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      contact: string;
      /** The small picture, which arrives faster. */
      small?: boolean;
    }, options?: Options): Promise<Picture>;
    /** Ask whether a person is online now, or when they last were. WhatsApp answers this only to a number that shows as online itself, so this number shows as online for that moment. */
    presence(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      contact: string;
    }, options?: Options): Promise<Seen>;
    /** Remove a person from the address book of this number. */
    remove(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      contact: string;
    }, options?: Options): Promise<Done>;
    /** Report a person to WhatsApp as spam, with their newest message as the proof. `contacts.block` blocks them as well. */
    report(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      contact: string;
    }, options?: Options): Promise<Done>;
    /** Save a person in the address book of this number. */
    save(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      contact: string;
    } & {
      /** The short name, which the app uses when it speaks to somebody. */
      first_name?: string | null;
      /** The full name for the address book. */
      name: string;
      /** Also save it in the address book of the phone. */
      on_phone?: boolean;
    }, options?: Options): Promise<Done>;
    /** Keep your own fields about a person, such as a customer number. They stay on this server, come with every message of this person in your webhooks, and the list of contacts can be searched by them. */
    setFields(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      contact: string;
    } & {
      /** Only the fields that change, such as `{"customer": 4711, "city": "Lisbon"}`. `null` takes one away. */
      fields: Record<string, unknown>;
    }, options?: Options): Promise<AllFields>;
    /** Write a note about a person. It stays on this server. */
    setNote(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      contact: string;
    } & {
      /** An empty note removes it. */
      note: string;
    }, options?: Options): Promise<Done>;
    /** Unblock a person. */
    unblock(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      contact: string;
    }, options?: Options): Promise<Done>;
    /** Show the statuses of a person again. */
    unmuteStatus(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      contact: string;
    }, options?: Options): Promise<Done>;
    /** Stop following when a person is online. */
    unwatch(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      contact: string;
    }, options?: Options): Promise<Done>;
    /** Follow when a person is online, told as `presence` events while your number shows as online too. */
    watch(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      contact: string;
    }, options?: Options): Promise<Done>;
  };
  devices: {
    /** Pass on what the browser answered to the passkey challenge. */
    answerPasskey(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & PasskeyAnswer, options?: Options): Promise<Done>;
    /** Read the bucket that gets a copy of the files of one device. */
    bucket(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    }, options?: Options): Promise<OwnBucket>;
    /** Change how a device behaves. Only the fields you send change. */
    changeSettings(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & {
      /** Let another number take over this device with its chats and history. Without it, WavePost unlinks the other number again, so the chats of two numbers never mix. */
      allow_other_number?: boolean;
      /** For a number on the official API: the template at Meta that carries its login codes. Meta takes codes in no other message. It is of the category `AUTHENTICATION`, with a button that copies the code. */
      code_template?: CodeTemplate | null;
      /** Fetch each file that arrives at once, when it has at most so many megabytes. 0 leaves it with WhatsApp until somebody opens it, and WhatsApp removes old files. */
      fetch_files_mb?: number;
      /** Your own notes about this device, such as `{"branch": "Lisbon", "customer": 4711}`. WhatsApp never sees them. */
      fields?: Record<string, unknown>;
      /** How many days of earlier messages the phone hands over when the number is linked, up to 1095. 0 takes none, and left out WhatsApp chooses. It counts the next time the number is linked. */
      history_days?: number | null;
      /** How many megabytes of earlier messages the phone may hand over at most when the number is linked, up to 102400. Left out, WhatsApp chooses. It counts the next time the number is linked. */
      history_mb?: number | null;
      /** The picture beside that name. It counts the next time the number is linked. With `history_days` above 90 it is always the one of Windows. */
      icon_on_phone?: Icon;
      /** Posts in channels are not stored and not told. */
      ignore_channels?: boolean;
      /** Do not store messages of groups, and send no webhooks for them. */
      ignore_groups?: boolean;
      /** Statuses of contacts are not stored and not told. */
      ignore_statuses?: boolean;
      /** For `important_via` on the official API: a template at Meta with one blank, which takes the whole text. Meta wants one for people who did not write to that number in the last 24 hours. */
      important_template?: ImportantTemplate | null;
      /** The device that carries the messages marked `important` while WhatsApp restricts this number or its phone is logged out: one on the official API, or one that hands its messages to your program, for SMS for example. */
      important_via?: string | null;
      /** Keep the words and the file of a message that its writer deletes for everyone. `deleted_at` says that it was deleted. */
      keep_deleted?: boolean;
      /** Keep only so many of the newest messages in each chat. Older ones are removed once an hour. Without a number the settings of the server decide. */
      keep_per_chat?: number | null;
      /** Show a preview of the first link in every text this number sends, also when the request does not ask for one. */
      link_previews?: boolean;
      /** Send read receipts for every message that arrives. */
      mark_read?: boolean;
      /** The name your phone shows for WavePost under Linked devices. It counts the next time the number is linked. */
      name_on_phone?: string | null;
      /** New chats this device may start per day. When left out it grows with the age of the link: 20 on the first day, no limit after a month. 0 means no limit. */
      new_chats_per_day?: number | null;
      /** New chats this device may start per minute. The server's setting counts when left out. 0 means no limit. */
      new_chats_per_minute?: number | null;
      /** This number only sends. What people write to it stays on the phone: it is not stored here, not told to your programs and sets off no rule. Receipts still come, and the words that end the blasts still work. */
      only_send?: boolean;
      /** Whoever sends exactly one of these words gets blasts again. */
      opt_in_words?: Array<string>;
      /** Sent once to a person who opts out. */
      opt_out_reply?: string | null;
      /** Whoever sends exactly one of these words gets no more blasts. */
      opt_out_words?: Array<string>;
      /** Mark a chat as read when this number writes in it, the way a phone does. People see then that you read them. */
      read_on_answer?: boolean;
      /** How many times in a row WavePost opens a lost connection anew before it leaves the device stopped. 0 stops it at the first cut. Without a number it never gives up. */
      reconnect_tries?: number | null;
      /** Files that are never fetched from WhatsApp, by ending or by type, such as `exe`, `apk` or `application/zip`. */
      refused_files?: Array<string>;
      /** Sent to the caller after a declined call. */
      reject_call_reply?: string | null;
      /** Decline every incoming call. */
      reject_calls?: boolean;
      /** Every so many hours the number sends a message to itself, which deletes itself again. When WhatsApp does not answer it, the connection is opened anew. 0 means never. */
      self_test_hours?: number;
      /** The hours in which this number writes to people who did not write in the last 24 hours. Outside of them such a message waits for the next opening. Answers go out at any time, and so does a message with `any_hour`. */
      send_hours?: Hours | null;
      /** Show this number as online all the time. Its phone stays silent for new messages then. */
      show_online?: boolean;
      /** Your own tags, to find and group your devices by, such as `north` or `test`. */
      tags?: Array<string>;
      /** Seconds a number may be away before `device.disconnected` tells your programs. A cut that ends sooner stays quiet. 0 tells every cut at once. */
      tell_offline_after?: number;
    }, options?: Options): Promise<DeviceSettings>;
    /** Check whether WhatsApp can be reached through a proxy, and from which address and country it leaves. */
    checkProxy(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & CheckProxy, options?: Options): Promise<Checked>;
    /** Confirm that the phone shows the same code. */
    confirmPasskey(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    }, options?: Options): Promise<Done>;
    /** Add a device. Link a number to it with the QR code or a pairing code. */
    create(input?: CreateDevice, options?: Options): Promise<Device>;
    /** Log a device out and delete it with its messages. */
    delete(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** Delete it here and say nothing to WhatsApp, so that the phone goes on listing it. For a number whose session runs somewhere else now. */
      keep_link?: boolean;
    }, options?: Options): Promise<Unlinked>;
    /** End the link for linking before its time. */
    endLinkPage(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    }, options?: Options): Promise<Done>;
    /** Put one number into one sealed file, with its keys, messages and settings, to go on with it on another server. */
    export(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & ExportDevice, options?: Options): Promise<Response>;
    /** Read one device, or wait until it is connected. */
    get(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** Answer once the number is connected, and after so many seconds at the latest, up to 50. `state` says which it was. */
      wait_seconds?: number;
    }, options?: Options): Promise<Device>;
    /** Read how a number is doing, in words: the connection, a restriction, what failed, how many people answer, and what to do about it. */
    health(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    }, options?: Options): Promise<Condition>;
    /** Bring in one number from a file of `devices.export`. It goes on without a new QR code. */
    import(input: ImportDevice, options?: Options): Promise<Carried>;
    /** Read until when the link for linking works, how many tries are left and whether a number was linked with it. */
    linkPage(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    }, options?: Options): Promise<LinkPage>;
    /** List the devices and how each one is doing. */
    list(input?: {
      /** A part of the id, the name or the number. */
      search?: string | null;
      /** Such as `logged_in` or `disconnected`. */
      state?: string | null;
      /** Only devices with this tag. */
      tag?: string | null;
    }, options?: Options): Promise<Array<Device>>;
    /** Read the last warnings and errors about one device, newest first. `server.log` has those of the whole server. */
    log(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    }, options?: Options): Promise<Array<Line>>;
    /** Unlink the number and keep the device. */
    logout(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    }, options?: Options): Promise<Unlinked>;
    /** Make a link that somebody opens to link their own number here, without a key. It works once, and a new one ends the one before it. */
    makeLinkPage(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & NewLinkPage, options?: Options): Promise<LinkPage>;
    /** Ask WhatsApp how many new chats this number may still start, and whether and until when it refuses them. */
    newChatLimit(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    }, options?: Options): Promise<NewChatLimit>;
    /** See how many new people a number wrote to each day, how many answered, and when WhatsApp held it back. */
    newChats(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** How many days to look back, up to 90. */
      days?: number | null;
    }, options?: Options): Promise<NewChats>;
    /** Get a code to type on the phone instead of scanning. */
    pairCode(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & Phone, options?: Options): Promise<PairCode>;
    /** Read whether linking waits for a passkey, with the challenge for the browser. */
    passkey(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    }, options?: Options): Promise<PasskeyStep>;
    /** Read which proxy a device goes through. */
    proxy(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    }, options?: Options): Promise<ProxyInfo>;
    /** Find the numbers nobody used for some days, and delete them with their messages when you say so. */
    purge(input: Purge, options?: Options): Promise<Purged>;
    /** Get the QR code that links a number to this device. */
    qr(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    }, options?: Options): Promise<Scan>;
    /** Close the connection to WhatsApp and open a new one. */
    reconnect(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    }, options?: Options): Promise<Done>;
    /** Stop copying files into the bucket of one device. What is there stays there. */
    removeBucket(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    }, options?: Options): Promise<Done>;
    /** Fetch the chats, contacts, labels and settings of the phone again, when they went out of step. */
    resync(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & DeviceResync, options?: Options): Promise<Resynced>;
    /** Copy every file of one device into a bucket of its own (Amazon S3, MinIO, R2). It is tried before it is kept. */
    setBucket(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & BucketWish, options?: Options): Promise<OwnBucket>;
    /** Give a device its own proxy, or take it away. A connected device connects again. */
    setProxy(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & SetProxy, options?: Options): Promise<ProxyInfo>;
    /** Change the device's own webhook. An empty url turns it off. A new url clears the secret and headers unless you send them too. */
    setWebhook(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & {
      /** Accept a certificate that cannot be verified. Only for a receiver on your own network. */
      accept_invalid_certificate?: boolean;
      /** Only events of these chats. Empty means every chat. */
      chats?: Array<Address>;
      /** Wait this many seconds after a message for more of the same chat, and give them in one event. Its `payload` is the first message, and `payload.messages` holds all of them. After a minute the event goes out in any case. */
      collect_seconds?: number;
      /** Put the file of a message into its event as base64 when it is at most this many megabytes. Zero puts in none. */
      embed_files_mb?: number;
      /** Put the message as WhatsApp sent it into its event as `payload.raw`, in the same JSON that `messages.raw` gives, where bytes are base64. Missing when `messages.raw` has nothing for it either. */
      embed_raw?: boolean;
      /** Put the name of the event behind the address, such as `/messages-upsert`. Only with the form of Evolution API. */
      event_in_address?: boolean;
      /** Event names, or `message.*` for a group of them. Empty means every event but `message.sent`, so that a bot that answers everything never answers itself. */
      events?: Array<string>;
      /** Whose form the events have. With `evolution_api` a receiver that was written for Evolution API goes on without a change, and `events` takes its names, such as `MESSAGES_UPSERT`. With `waha` the same goes for WAHA and names such as `message.any`, with `openwa` for OpenWA and names such as `message.received`, and with `wuzapi` or `wuzapi_json` for WuzAPI and names such as `ReadReceipt`. With `google_sheets` every message that came or went is a row in your Google Sheet: `url` is the address of the script in it and `secret` the key in that script. */
      form?: Form;
      /** Extra headers for the receiver, such as an authorization. */
      headers?: Record<string, string>;
      /** Only messages of these kinds, such as `text` or `image`. Empty means every kind. Other events are not affected. */
      kinds?: Array<string>;
      /** Take one event and no more, for a program that asks something and waits for the answer. The webhook is gone when that event was delivered or given up. */
      once?: boolean;
      /** Pause this webhook by itself when this many events in a row could not be delivered. Zero never does. What comes meanwhile waits for up to a week, and one event is tried again at least every five minutes. When it is taken, all go on in their order. Saving the webhook, for example with `paused: false`, lets them go on at once. */
      pause_after_failures?: number;
      /** The webhook stays and gets nothing. */
      paused?: boolean;
      /** How many times an event is sent again when the receiver does not take it. Zero means one try and no more. Left out, it is ten times within about a day. */
      retries?: number | null;
      /** Wait equally long before every new try: `retry_wait_seconds`, or five seconds without it. */
      retry_same_wait?: boolean;
      /** Seconds before the second try. Each later wait is twice as long as the one before, up to eight hours. Left out, the waits go from five seconds to eight hours. */
      retry_wait_seconds?: number | null;
      /** Signs every request. The server's own secret is used when you leave it out. */
      secret?: string | null;
      /** Nothing from channels. */
      skip_channels?: boolean;
      /** Leave out chats with one person. */
      skip_direct?: boolean;
      /** Nothing from groups. */
      skip_groups?: boolean;
      /** Leave out what this number sent itself. */
      skip_own?: boolean;
      /** No statuses of contacts. */
      skip_statuses?: boolean;
      /** Gone after this moment, in Unix seconds. */
      until?: number | null;
      /** Where to send the events. Several addresses are separated by commas. A queue server can stand here too: `amqp://user:password@host/vhost?queue=name` for RabbitMQ, `nats://host/subject`, `kafka://host/topic`, `sqs://key:secret@sqs.region.amazonaws.com/account/queue` or `pusher://key:secret@host/app`. Its password is shown as `***`, and stays as it is when you save it that way. */
      url?: string;
    }, options?: Options): Promise<Webhook>;
    /** Read how a device behaves: pace, opt-out words, calls and what it ignores. */
    settings(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    }, options?: Options): Promise<DeviceSettings>;
    /** Connect a stopped device again. */
    start(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    }, options?: Options): Promise<Done>;
    /** Start several devices in one step, one after another. */
    startMany(input?: Several, options?: Options): Promise<Array<Switched>>;
    /** Count the messages of one number, or of one chat: by day or hour, by kind, and who writes most. */
    stats(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** Only this chat. For a group the answer also says who wrote most. */
      chat?: string | null;
      /** This many days, today included: 1 to 366, 30 when left out. */
      days?: number | null;
      /** One number per day, or per hour for at most 31 days. */
      each?: "day" | "hour";
      /** Such as `Europe/London`. Where a day begins depends on it. UTC when left out. */
      time_zone?: string | null;
    }, options?: Options): Promise<Stats>;
    /** Close the connection and leave the device stopped, also after a restart. The number stays linked, and messages wait until it is started. */
    stop(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    }, options?: Options): Promise<Done>;
    /** Stop several devices in one step. They stay linked, and messages wait until they are started. */
    stopMany(input?: Several, options?: Options): Promise<Array<Switched>>;
    /** List the tags of your devices, and which device has which. `devices.change_settings` sets them. */
    tags(input?: Record<string, never>, options?: Options): Promise<Array<Tag>>;
    /** Test a number: it sends a message to itself, which deletes itself again. When WhatsApp does not answer, the connection is opened anew. */
    test(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    }, options?: Options): Promise<SelfTest>;
    /** Write, read and remove a small file in the bucket of one device. */
    testBucket(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    }, options?: Options): Promise<Done>;
    /** Read the device's own webhook. */
    webhook(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    }, options?: Options): Promise<Webhook>;
  };
  events: {
    /** Read what happened since the last event you know, or wait for the next one. The live stream is at `/v1/events`. */
    list(input?: {
      /** The `id` of the last event you have. 0 starts at the oldest that is kept, and so does leaving it out, except together with `wait_seconds`: that starts now. */
      after?: number | null;
      /** Only what happens on this device. */
      device?: string | null;
      /** Only these, with commas between them: `message`, or `message.*` for a group of them. `message` is one that came in. */
      events?: string | null;
      /** 1 to 1000, 100 when left out. */
      limit?: number | null;
      /** Wait up to this long, 1 to 50 seconds, when nothing has happened yet. The answer comes with the first event. */
      wait_seconds?: number;
    }, options?: Options): Promise<Array<Event>>;
  };
  followUps: {
    /** Write a follow-up: a few messages that go out one after the other until the person answers. */
    create(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & NewFollowUp, options?: Options): Promise<FollowUp>;
    /** Delete a follow-up. Nobody gets the rest of it. */
    delete(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the follow-up, from `follow_ups.list`. */
      id: string;
    }, options?: Options): Promise<Done>;
    /** Read one follow-up. */
    get(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the follow-up, from `follow_ups.list`. */
      id: string;
    }, options?: Options): Promise<FollowUp>;
    /** List the follow-ups with how many people answered. */
    list(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    }, options?: Options): Promise<Array<FollowUp>>;
    /** List the people of a follow-up and where each one stands, newest first. */
    people(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the follow-up, from `follow_ups.list`. */
      id: string;
      /** The `n` of the last one you have, for the next page. */
      before?: number | null;
      /** 1 to 500, 100 when left out. */
      limit?: number | null;
      /** Only people in this state: `waiting`, `answered`, `completed`, `stopped`, `opted_out` or `failed`. */
      status?: string | null;
    }, options?: Options): Promise<Array<FollowUpPerson>>;
    /** Start a follow-up for one or more people. It ends for each as soon as they answer. */
    start(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the follow-up, from `follow_ups.list`. */
      id: string;
    } & {
      /** 1 to 10,000 people. `{{name}}` is filled in by itself for somebody you know by name. */
      people: Array<{
        to: string;
        /** Values for the places in the message, such as `{"name": "Ana"}`. */
        variables?: Record<string, string>;
      }>;
    }, options?: Options): Promise<FollowUpStarted>;
    /** End a follow-up for some people, or for everyone who still waits. */
    stop(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the follow-up, from `follow_ups.list`. */
      id: string;
    } & {
      /** The people it ends for. Everyone who still waits when left out. */
      to?: Array<string> | null;
    }, options?: Options): Promise<Ended>;
    /** Change a follow-up. People in the middle of it go on with the new messages. */
    update(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      id: string;
    } & {
      /** What you call the follow-up in lists. */
      name?: string;
      /** 1 to 20 messages, in their order. */
      steps?: Array<{
        /** Seconds after the message before it, or after the start. 86400 is a day. */
        after_seconds: number;
        /** What to send. `{{name}}` becomes the value of the person. */
        content: {
          /** Show a preview of the first link in the text. */
          link_preview?: boolean;
          text: string;
          type: "text";
        } | {
          description?: string | null;
          /** A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself. */
          picture?: {
            base64?: string | null;
            id?: string | null;
            /** Found from the file itself when left out. */
            mime?: string | null;
            /** The file name people see. */
            name?: string | null;
            url?: string | null;
          } | null;
          /** Text above the link. */
          text?: string | null;
          title?: string | null;
          type: "link";
          url: string;
        } | {
          caption?: string | null;
          /** Shrink it to 1600 pixels first, like the phone app does. */
          compress?: boolean;
          /** A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself. */
          file: {
            base64?: string | null;
            id?: string | null;
            /** Found from the file itself when left out. */
            mime?: string | null;
            /** The file name people see. */
            name?: string | null;
            url?: string | null;
          };
          type: "image";
          view_once?: boolean;
        } | {
          caption?: string | null;
          /** Shrink it to 1280 pixels first, like the phone app does. */
          compress?: boolean;
          /** A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself. */
          file: {
            base64?: string | null;
            id?: string | null;
            /** Found from the file itself when left out. */
            mime?: string | null;
            /** The file name people see. */
            name?: string | null;
            url?: string | null;
          };
          type: "video";
          view_once?: boolean;
        } | {
          caption?: string | null;
          /** A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself. */
          file: {
            base64?: string | null;
            id?: string | null;
            /** Found from the file itself when left out. */
            mime?: string | null;
            /** The file name people see. */
            name?: string | null;
            url?: string | null;
          };
          type: "gif";
        } | {
          /** A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself. */
          file: {
            base64?: string | null;
            id?: string | null;
            /** Found from the file itself when left out. */
            mime?: string | null;
            /** The file name people see. */
            name?: string | null;
            url?: string | null;
          };
          type: "video_note";
        } | {
          /** A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself. */
          file: {
            base64?: string | null;
            id?: string | null;
            /** Found from the file itself when left out. */
            mime?: string | null;
            /** The file name people see. */
            name?: string | null;
            url?: string | null;
          };
          type: "voice";
          view_once?: boolean;
        } | {
          /** A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself. */
          file: {
            base64?: string | null;
            id?: string | null;
            /** Found from the file itself when left out. */
            mime?: string | null;
            /** The file name people see. */
            name?: string | null;
            url?: string | null;
          };
          type: "audio";
        } | {
          caption?: string | null;
          /** A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself. */
          file: {
            base64?: string | null;
            id?: string | null;
            /** Found from the file itself when left out. */
            mime?: string | null;
            /** The file name people see. */
            name?: string | null;
            url?: string | null;
          };
          type: "document";
        } | {
          /** A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself. */
          file: {
            base64?: string | null;
            id?: string | null;
            /** Found from the file itself when left out. */
            mime?: string | null;
            /** The file name people see. */
            name?: string | null;
            url?: string | null;
          };
          type: "sticker";
        } | {
          address?: string | null;
          latitude: number;
          longitude: number;
          name?: string | null;
          /** Shown on the message in place of the map. */
          picture?: {
            base64?: string | null;
            id?: string | null;
            /** Found from the file itself when left out. */
            mime?: string | null;
            /** The file name people see. */
            name?: string | null;
            url?: string | null;
          } | null;
          type: "location";
          url?: string | null;
        } | {
          accuracy_meters?: number | null;
          caption?: string | null;
          /** Direction in degrees from north. */
          heading?: number | null;
          latitude: number;
          longitude: number;
          /** Shown on the message in place of the map. */
          picture?: {
            base64?: string | null;
            id?: string | null;
            /** Found from the file itself when left out. */
            mime?: string | null;
            /** The file name people see. */
            name?: string | null;
            url?: string | null;
          } | null;
          /** Counts up with every update of the same live location. */
          sequence?: number;
          /** Meters per second. */
          speed?: number | null;
          type: "live_location";
        } | {
          contacts: Array<{
            email?: string | null;
            name: string;
            organization?: string | null;
            /** Phone number with country code. The person can then be opened in WhatsApp with one tap. */
            phone?: string | null;
            url?: string | null;
            /** A complete vCard. It replaces the other fields. */
            vcard?: string | null;
          }>;
          type: "contacts";
        } | {
          /** How many answers one person may pick. One when left out. */
          choices?: number;
          /** When the voting ends, in seconds since 1970. A vote after it does not count. */
          ends_at?: number | null;
          /** The people in the chat do not see who voted for what. You still do. */
          hidden_voters?: boolean;
          /** 2 to 12 answers. */
          options: Array<string>;
          question: string;
          type: "poll";
        } | {
          /** The right answer, written exactly like in `options`. */
          correct: string;
          options: Array<string>;
          question: string;
          type: "quiz";
        } | {
          /** Set when it was called off, which `messages.call_off` does. */
          canceled?: boolean;
          description?: string | null;
          ends_at?: number | null;
          /** Let people bring guests. */
          extra_guests?: boolean;
          join_link?: string | null;
          name: string;
          place?: {
            address?: string | null;
            latitude: number;
            longitude: number;
            name?: string | null;
          } | null;
          /** Unix time in seconds. */
          starts_at: number;
          type: "event";
        } | {
          /** The text on the button that opens the list. */
          button: string;
          footer?: string | null;
          sections: Array<{
            rows: Array<{
              description?: string | null;
              /** Comes back in the webhook when someone picks this row. */
              id: string;
              title: string;
            }>;
            title?: string;
          }>;
          text: string;
          title?: string | null;
          type: "list";
        } | {
          buttons: Array<{
            id: string;
            text: string;
            type: "reply";
          } | {
            text: string;
            type: "url";
            url: string;
          } | {
            phone: string;
            text: string;
            type: "call";
          } | {
            code: string;
            text: string;
            type: "copy";
          } | {
            key: string;
            /** What a Pix key is. */
            key_type: "cpf" | "cnpj" | "email" | "phone" | "random";
            /** Who gets the money, as people see it. */
            name: string;
            type: "pix";
          } | {
            name: string;
            params: unknown;
            type: "other";
          }>;
          /** A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself. */
          file?: {
            base64?: string | null;
            id?: string | null;
            /** Found from the file itself when left out. */
            mime?: string | null;
            /** The file name people see. */
            name?: string | null;
            url?: string | null;
          } | null;
          footer?: string | null;
          text: string;
          title?: string | null;
          type: "buttons";
        } | {
          /** 2 to 10 cards. */
          cards: Array<{
            buttons: Array<{
              id: string;
              text: string;
              type: "reply";
            } | {
              text: string;
              type: "url";
              url: string;
            } | {
              phone: string;
              text: string;
              type: "call";
            } | {
              code: string;
              text: string;
              type: "copy";
            } | {
              key: string;
              /** What a Pix key is. */
              key_type: "cpf" | "cnpj" | "email" | "phone" | "random";
              /** Who gets the money, as people see it. */
              name: string;
              type: "pix";
            } | {
              name: string;
              params: unknown;
              type: "other";
            }>;
            /** An image or a video. */
            file: {
              base64?: string | null;
              id?: string | null;
              /** Found from the file itself when left out. */
              mime?: string | null;
              /** The file name people see. */
              name?: string | null;
              url?: string | null;
            };
            footer?: string | null;
            text: string;
            title?: string;
          }>;
          footer?: string | null;
          text: string;
          type: "carousel";
        } | {
          /** Three letters, such as `USD`. */
          currency?: string | null;
          description?: string | null;
          /** A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself. */
          file?: {
            base64?: string | null;
            id?: string | null;
            /** Found from the file itself when left out. */
            mime?: string | null;
            /** The file name people see. */
            name?: string | null;
            url?: string | null;
          } | null;
          footer?: string | null;
          /** The business that owns the catalog. */
          owner: string;
          price?: number | null;
          product_id: string;
          /** Lower than the price, which is then shown crossed out. */
          sale_price?: number | null;
          text?: string | null;
          title: string;
          type: "product";
          url?: string | null;
        } | {
          /** The text on the button that opens the list. */
          button: string;
          footer?: string | null;
          /** The business that owns the catalog. */
          owner: string;
          /** At most 30 products in all. The picture of the first one is on the message. */
          sections: Array<{
            /** The ids of the products, from `business.products`. */
            products: Array<string>;
            title?: string;
          }>;
          text: string;
          title?: string | null;
          type: "products";
        } | {
          description?: string | null;
          /** A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself. */
          file?: {
            base64?: string | null;
            id?: string | null;
            /** Found from the file itself when left out. */
            mime?: string | null;
            /** The file name people see. */
            name?: string | null;
            url?: string | null;
          } | null;
          footer?: string | null;
          /** The business that owns the catalog. */
          owner: string;
          text?: string | null;
          title: string;
          type: "catalog";
        } | {
          currency?: string | null;
          /** How many products. */
          items?: number | null;
          /** The id of the order. */
          order: string;
          /** The business that sells them. */
          seller?: string | null;
          text?: string | null;
          title?: string | null;
          /** Opens the order. WhatsApp makes it together with the id. */
          token: string;
          /** The total times 1000. */
          total_1000?: number | null;
          type: "order";
        } | {
          bill: {
            /** Three letters, such as `BRL`. */
            currency: string;
            /** Nothing has to be delivered. */
            digital?: boolean;
            discount?: number | null;
            items: Array<{
              /** Your own code of the product. */
              code?: string | null;
              name: string;
              /** For one piece. */
              price: number;
              quantity?: number;
              /** Lower than the price, which is then shown crossed out. */
              sale_price?: number | null;
            }>;
            /** The ways to pay. Without one the bill only shows what was ordered. */
            pay?: Array<{
              key: string;
              /** What a Pix key is. */
              key_type: "cpf" | "cnpj" | "email" | "phone" | "random";
              /** Who gets the money, as people see it. */
              name: string;
              type: "pix";
            } | {
              code: string;
              key: string;
              /** What a Pix key is. */
              key_type: "cpf" | "cnpj" | "email" | "phone" | "random";
              name: string;
              type: "pix_code";
            } | {
              type: "link";
              url: string;
            } | {
              number: string;
              type: "boleto";
            } | {
              settings: unknown;
              type: "other";
            }>;
            /** Your own number of the order. `messages.send_order_status` names it again. */
            reference: string;
            shipping?: number | null;
            tax?: number | null;
          };
          /** An image above it. */
          file?: {
            base64?: string | null;
            id?: string | null;
            /** Found from the file itself when left out. */
            mime?: string | null;
            /** The file name people see. */
            name?: string | null;
            url?: string | null;
          } | null;
          footer?: string | null;
          text: string;
          type: "bill";
        } | {
          footer?: string | null;
          /** Why, such as the reason it was cancelled. */
          note?: string | null;
          /** The `reference` of the bill. */
          reference: string;
          /** How far an order is. */
          status: "pending" | "processing" | "partially_shipped" | "shipped" | "completed" | "canceled";
          text: string;
          type: "order_status";
        } | {
          /** A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself. */
          file: {
            base64?: string | null;
            id?: string | null;
            /** Found from the file itself when left out. */
            mime?: string | null;
            /** The file name people see. */
            name?: string | null;
            url?: string | null;
          };
          note?: string | null;
          /** Your own number of the invoice. */
          token?: string | null;
          type: "invoice";
        } | {
          amount: number;
          /** Three letters, such as `INR`. */
          currency: string;
          /** Unix time in seconds. */
          expires_at?: number | null;
          note?: string | null;
          type: "payment_request";
        } | {
          /** Set when it was called off, which `messages.call_off` does. */
          canceled?: boolean;
          /** Unix time in seconds. */
          starts_at: number;
          title: string;
          type: "scheduled_call";
          video?: boolean;
        } | {
          caption?: string | null;
          /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
          channel: string;
          name: string;
          /** The picture on the card. */
          picture?: {
            base64?: string | null;
            id?: string | null;
            /** Found from the file itself when left out. */
            mime?: string | null;
            /** The file name people see. */
            name?: string | null;
            url?: string | null;
          } | null;
          type: "channel_invite";
        } | {
          /** Such as `{"extendedTextMessage": {"text": "Hello"}}`. Bytes are base64. It goes out as it is, without mentions or an answer added. */
          message: unknown;
          type: "raw";
        } | {
          caption?: string | null;
          /** The code at the end of the invite link, or the one a group operation returned for this person. */
          code: string;
          expires_at?: number | null;
          /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
          group: string;
          name: string;
          type: "group_invite";
        } | {
          caption?: string | null;
          /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
          channel: string;
          expires_at?: number | null;
          name: string;
          type: "channel_admin_invite";
        } | {
          /** 2 to 30 images or videos. */
          items: Array<{
            caption?: string | null;
            /** An image or a video. */
            file: {
              base64?: string | null;
              id?: string | null;
              /** Found from the file itself when left out. */
              mime?: string | null;
              /** The file name people see. */
              name?: string | null;
              url?: string | null;
            };
          }>;
          type: "album";
        } | {
          type: "phone_request";
        } | {
          footer?: string | null;
          text: string;
          type: "location_request";
        } | {
          /** What fills the blanks, in Meta's own form: `[{"type": "body", "parameters": [{"type": "text", "text": "Ben"}]}]`. */
          components?: Array<unknown>;
          /** The language of the template as Meta writes it, such as `id` or `en_US`. */
          language: string;
          name: string;
          type: "template";
        } | {
          /** The text on the button that opens the form. */
          button: string;
          /** What the first screen gets to show. */
          data?: unknown;
          /** Send a flow that is not published yet, to try it. */
          draft?: boolean;
          /** The id of the flow, or its name. */
          flow: string;
          footer?: string | null;
          /** The first screen. Without it, the endpoint of the flow is asked. */
          screen?: string | null;
          text: string;
          title?: string | null;
          /** Your own word for this one form. It comes back with the answers. */
          token?: string | null;
          type: "flow";
        } | {
          kind: string;
          text?: string | null;
          type: "other";
        } | {
          reason: string;
          type: "unreadable";
        } | {
          description?: string | null;
          /** Where it was picked: `list`, `buttons`, `template` or `interactive`. */
          from?: string;
          id: string;
          text: string;
          type: "choice";
        };
      }>;
    }, options?: Options): Promise<FollowUp>;
  };
  groups: {
    /** Add people to a group. */
    add(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      group: string;
    } & {
      /** The people it is about: phone numbers or ids. */
      participants: Array<string>;
    }, options?: Options): Promise<Array<Change>>;
    /** Let people in who asked to join a group. */
    approve(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      group: string;
    } & {
      /** The people it is about: phone numbers or ids. */
      participants: Array<string>;
    }, options?: Options): Promise<Array<Change>>;
    /** Create a group. Whoever could not be added is named in `not_added`. */
    create(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & GroupCreate, options?: Options): Promise<Group>;
    /** Take the admin role from people in a group. */
    demote(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      group: string;
    } & {
      /** The people it is about: phone numbers or ids. */
      participants: Array<string>;
    }, options?: Options): Promise<Array<Change>>;
    /** Change the description of a group. Leave the text empty to remove it. */
    describe(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      group: string;
    } & {
      /** The words under the name of the group. Empty takes them away. */
      description?: string;
    }, options?: Options): Promise<Done>;
    /** Read one group with its participants and settings. */
    get(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      group: string;
    }, options?: Options): Promise<Group>;
    /** Read the invite link of a group. */
    invite(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      group: string;
    }, options?: Options): Promise<Invite>;
    /** Join a group with an invite link. */
    join(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & GroupJoin, options?: Options): Promise<Joined>;
    /** Join a group with a private invitation that an admin sent to this number. */
    joinPrivate(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & GroupJoinPrivate, options?: Options): Promise<Joined>;
    /** Leave a group. */
    leave(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      group: string;
    }, options?: Options): Promise<Done>;
    /** List the groups this number is in. */
    list(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** Also ask for the people, the settings and the dates. */
      details?: boolean;
      /** 1 or more, in the order of their names. All of them when left out. A shorter answer is the last one. */
      limit?: number | null;
      /** Only groups with this person in them. */
      member?: string | null;
      /** How many to leave out from the beginning, for the next page. */
      offset?: number | null;
      /** Only groups with these words in their name. */
      search?: string | null;
    }, options?: Options): Promise<Array<Group>>;
    /** Set the label that members see next to this number in a group. */
    memberLabel(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      group: string;
    } & {
      /** The words beside your name in this group. Empty takes them away. */
      label?: string;
    }, options?: Options): Promise<Done>;
    /** Download the members of a group as a table: phone, name, role, label, username and id. */
    membersFile(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      group: string;
    }, options?: Options): Promise<Response>;
    /** Read the address of a group's picture. */
    picture(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      group: string;
      /** Read the picture of the community itself. */
      community?: boolean;
      /** The small picture, which arrives faster. */
      small?: boolean;
    }, options?: Options): Promise<Picture>;
    /** Look at a group behind an invite link without joining it. */
    preview(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The link, or only the code at its end. */
      invite: string;
    }, options?: Options): Promise<Group>;
    /** Make people admin of a group. */
    promote(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      group: string;
    } & {
      /** The people it is about: phone numbers or ids. */
      participants: Array<string>;
    }, options?: Options): Promise<Array<Change>>;
    /** Refuse people who asked to join a group. */
    reject(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      group: string;
    } & {
      /** The people it is about: phone numbers or ids. */
      participants: Array<string>;
    }, options?: Options): Promise<Array<Change>>;
    /** Remove people from a group. */
    remove(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      group: string;
    } & {
      /** The people it is about: phone numbers or ids. */
      participants: Array<string>;
    }, options?: Options): Promise<Array<Change>>;
    /** Remove the picture of a group. */
    removePicture(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      group: string;
    }, options?: Options): Promise<Done>;
    /** Rename a group. */
    rename(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      group: string;
    } & {
      /** The name of the group. */
      name: string;
    }, options?: Options): Promise<Done>;
    /** Report messages to the admins of a group. */
    report(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      group: string;
    } & {
      /** The ids of the messages to report. */
      message_ids: Array<string>;
    }, options?: Options): Promise<Done>;
    /** Report a group to WhatsApp, with its newest message as the proof. */
    reportToWhatsapp(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      group: string;
    }, options?: Options): Promise<Done>;
    /** List the messages that members reported to the admins. */
    reports(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      group: string;
    }, options?: Options): Promise<Array<Report>>;
    /** List the people who asked to join a group. */
    requests(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      group: string;
    }, options?: Options): Promise<Array<JoinRequest>>;
    /** Replace the invite link of a group. The old link stops working. */
    resetInvite(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      group: string;
    }, options?: Options): Promise<Invite>;
    /** Change the picture of a group. */
    setPicture(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      group: string;
    } & {
      /** A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself. */
      picture: {
        base64?: string | null;
        id?: string | null;
        /** Found from the file itself when left out. */
        mime?: string | null;
        /** The file name people see. */
        name?: string | null;
        url?: string | null;
      };
    }, options?: Options): Promise<Done>;
    /** Change the settings of a group. Only the fields you send change. */
    settings(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      group: string;
    } & {
      /** Members can report messages to the admins. */
      admin_reports?: boolean | null;
      /** An admin decides about everybody who wants to join. */
      approve_members?: boolean | null;
      /** Messages that were forwarded many times cannot be sent here. */
      block_frequently_forwarded?: boolean | null;
      /** 0 turns disappearing messages off. */
      disappearing_seconds?: number | null;
      /** Stop people from saving media and sharing messages outside the group. */
      limit_sharing?: boolean | null;
      /** Every member may add people, not only admins. */
      members_can_add?: boolean | null;
      /** Every member may see and share the link. */
      members_can_share_link?: boolean | null;
      /** Only admins change the name, the picture and the description. */
      only_admins_edit?: boolean | null;
      /** Only admins write. */
      only_admins_send?: boolean | null;
      /** New members can read earlier messages. */
      share_history?: boolean | null;
    }, options?: Options): Promise<Done>;
    /** Count what each member of a group wrote, when each wrote last, and who stays silent. */
    stats(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The address of the group. */
      group: string;
      /** How many days back, today included, up to 366. */
      days?: number;
    }, options?: Options): Promise<GroupStats>;
  };
  incoming: {
    /** Get an address that a shop, a form or a monitor calls. What it sends, as JSON or a form, becomes a message. */
    create(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & IncomingWish, options?: Options): Promise<Incoming>;
    /** Remove an incoming webhook. Its address stops working. */
    delete(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the incoming webhook, from `incoming.list`. */
      id: string;
    }, options?: Options): Promise<Done>;
    /** Read one incoming webhook, with its newest 10 calls and the fields they brought. */
    get(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the incoming webhook, from `incoming.list`. */
      id: string;
    }, options?: Options): Promise<Incoming>;
    /** List the addresses that turn a call into a message. */
    list(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    }, options?: Options): Promise<Array<Incoming>>;
    /** Get a new address for an incoming webhook. The old one stops at once. */
    renew(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the incoming webhook, from `incoming.list`. */
      id: string;
    }, options?: Options): Promise<Incoming>;
    /** Try an incoming webhook with fields of your choice. It sends a real message. */
    test(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the incoming webhook, from `incoming.list`. */
      id: string;
    } & {
      /** What the other program would send, such as `{"phone": "447700900123", "id": 7}`. */
      fields: Record<string, unknown>;
    }, options?: Options): Promise<IncomingTried>;
    /** Change an incoming webhook. Its address stays, and only the fields you send change. */
    update(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      id: string;
    } & {
      /** The message, with places in any of its texts. */
      content?: {
        /** Show a preview of the first link in the text. */
        link_preview?: boolean;
        text: string;
        type: "text";
      } | {
        description?: string | null;
        /** A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself. */
        picture?: {
          base64?: string | null;
          id?: string | null;
          /** Found from the file itself when left out. */
          mime?: string | null;
          /** The file name people see. */
          name?: string | null;
          url?: string | null;
        } | null;
        /** Text above the link. */
        text?: string | null;
        title?: string | null;
        type: "link";
        url: string;
      } | {
        caption?: string | null;
        /** Shrink it to 1600 pixels first, like the phone app does. */
        compress?: boolean;
        /** A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself. */
        file: {
          base64?: string | null;
          id?: string | null;
          /** Found from the file itself when left out. */
          mime?: string | null;
          /** The file name people see. */
          name?: string | null;
          url?: string | null;
        };
        type: "image";
        view_once?: boolean;
      } | {
        caption?: string | null;
        /** Shrink it to 1280 pixels first, like the phone app does. */
        compress?: boolean;
        /** A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself. */
        file: {
          base64?: string | null;
          id?: string | null;
          /** Found from the file itself when left out. */
          mime?: string | null;
          /** The file name people see. */
          name?: string | null;
          url?: string | null;
        };
        type: "video";
        view_once?: boolean;
      } | {
        caption?: string | null;
        /** A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself. */
        file: {
          base64?: string | null;
          id?: string | null;
          /** Found from the file itself when left out. */
          mime?: string | null;
          /** The file name people see. */
          name?: string | null;
          url?: string | null;
        };
        type: "gif";
      } | {
        /** A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself. */
        file: {
          base64?: string | null;
          id?: string | null;
          /** Found from the file itself when left out. */
          mime?: string | null;
          /** The file name people see. */
          name?: string | null;
          url?: string | null;
        };
        type: "video_note";
      } | {
        /** A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself. */
        file: {
          base64?: string | null;
          id?: string | null;
          /** Found from the file itself when left out. */
          mime?: string | null;
          /** The file name people see. */
          name?: string | null;
          url?: string | null;
        };
        type: "voice";
        view_once?: boolean;
      } | {
        /** A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself. */
        file: {
          base64?: string | null;
          id?: string | null;
          /** Found from the file itself when left out. */
          mime?: string | null;
          /** The file name people see. */
          name?: string | null;
          url?: string | null;
        };
        type: "audio";
      } | {
        caption?: string | null;
        /** A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself. */
        file: {
          base64?: string | null;
          id?: string | null;
          /** Found from the file itself when left out. */
          mime?: string | null;
          /** The file name people see. */
          name?: string | null;
          url?: string | null;
        };
        type: "document";
      } | {
        /** A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself. */
        file: {
          base64?: string | null;
          id?: string | null;
          /** Found from the file itself when left out. */
          mime?: string | null;
          /** The file name people see. */
          name?: string | null;
          url?: string | null;
        };
        type: "sticker";
      } | {
        address?: string | null;
        latitude: number;
        longitude: number;
        name?: string | null;
        /** Shown on the message in place of the map. */
        picture?: {
          base64?: string | null;
          id?: string | null;
          /** Found from the file itself when left out. */
          mime?: string | null;
          /** The file name people see. */
          name?: string | null;
          url?: string | null;
        } | null;
        type: "location";
        url?: string | null;
      } | {
        accuracy_meters?: number | null;
        caption?: string | null;
        /** Direction in degrees from north. */
        heading?: number | null;
        latitude: number;
        longitude: number;
        /** Shown on the message in place of the map. */
        picture?: {
          base64?: string | null;
          id?: string | null;
          /** Found from the file itself when left out. */
          mime?: string | null;
          /** The file name people see. */
          name?: string | null;
          url?: string | null;
        } | null;
        /** Counts up with every update of the same live location. */
        sequence?: number;
        /** Meters per second. */
        speed?: number | null;
        type: "live_location";
      } | {
        contacts: Array<{
          email?: string | null;
          name: string;
          organization?: string | null;
          /** Phone number with country code. The person can then be opened in WhatsApp with one tap. */
          phone?: string | null;
          url?: string | null;
          /** A complete vCard. It replaces the other fields. */
          vcard?: string | null;
        }>;
        type: "contacts";
      } | {
        /** How many answers one person may pick. One when left out. */
        choices?: number;
        /** When the voting ends, in seconds since 1970. A vote after it does not count. */
        ends_at?: number | null;
        /** The people in the chat do not see who voted for what. You still do. */
        hidden_voters?: boolean;
        /** 2 to 12 answers. */
        options: Array<string>;
        question: string;
        type: "poll";
      } | {
        /** The right answer, written exactly like in `options`. */
        correct: string;
        options: Array<string>;
        question: string;
        type: "quiz";
      } | {
        /** Set when it was called off, which `messages.call_off` does. */
        canceled?: boolean;
        description?: string | null;
        ends_at?: number | null;
        /** Let people bring guests. */
        extra_guests?: boolean;
        join_link?: string | null;
        name: string;
        place?: {
          address?: string | null;
          latitude: number;
          longitude: number;
          name?: string | null;
        } | null;
        /** Unix time in seconds. */
        starts_at: number;
        type: "event";
      } | {
        /** The text on the button that opens the list. */
        button: string;
        footer?: string | null;
        sections: Array<{
          rows: Array<{
            description?: string | null;
            /** Comes back in the webhook when someone picks this row. */
            id: string;
            title: string;
          }>;
          title?: string;
        }>;
        text: string;
        title?: string | null;
        type: "list";
      } | {
        buttons: Array<{
          id: string;
          text: string;
          type: "reply";
        } | {
          text: string;
          type: "url";
          url: string;
        } | {
          phone: string;
          text: string;
          type: "call";
        } | {
          code: string;
          text: string;
          type: "copy";
        } | {
          key: string;
          /** What a Pix key is. */
          key_type: "cpf" | "cnpj" | "email" | "phone" | "random";
          /** Who gets the money, as people see it. */
          name: string;
          type: "pix";
        } | {
          name: string;
          params: unknown;
          type: "other";
        }>;
        /** A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself. */
        file?: {
          base64?: string | null;
          id?: string | null;
          /** Found from the file itself when left out. */
          mime?: string | null;
          /** The file name people see. */
          name?: string | null;
          url?: string | null;
        } | null;
        footer?: string | null;
        text: string;
        title?: string | null;
        type: "buttons";
      } | {
        /** 2 to 10 cards. */
        cards: Array<{
          buttons: Array<{
            id: string;
            text: string;
            type: "reply";
          } | {
            text: string;
            type: "url";
            url: string;
          } | {
            phone: string;
            text: string;
            type: "call";
          } | {
            code: string;
            text: string;
            type: "copy";
          } | {
            key: string;
            /** What a Pix key is. */
            key_type: "cpf" | "cnpj" | "email" | "phone" | "random";
            /** Who gets the money, as people see it. */
            name: string;
            type: "pix";
          } | {
            name: string;
            params: unknown;
            type: "other";
          }>;
          /** An image or a video. */
          file: {
            base64?: string | null;
            id?: string | null;
            /** Found from the file itself when left out. */
            mime?: string | null;
            /** The file name people see. */
            name?: string | null;
            url?: string | null;
          };
          footer?: string | null;
          text: string;
          title?: string;
        }>;
        footer?: string | null;
        text: string;
        type: "carousel";
      } | {
        /** Three letters, such as `USD`. */
        currency?: string | null;
        description?: string | null;
        /** A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself. */
        file?: {
          base64?: string | null;
          id?: string | null;
          /** Found from the file itself when left out. */
          mime?: string | null;
          /** The file name people see. */
          name?: string | null;
          url?: string | null;
        } | null;
        footer?: string | null;
        /** The business that owns the catalog. */
        owner: string;
        price?: number | null;
        product_id: string;
        /** Lower than the price, which is then shown crossed out. */
        sale_price?: number | null;
        text?: string | null;
        title: string;
        type: "product";
        url?: string | null;
      } | {
        /** The text on the button that opens the list. */
        button: string;
        footer?: string | null;
        /** The business that owns the catalog. */
        owner: string;
        /** At most 30 products in all. The picture of the first one is on the message. */
        sections: Array<{
          /** The ids of the products, from `business.products`. */
          products: Array<string>;
          title?: string;
        }>;
        text: string;
        title?: string | null;
        type: "products";
      } | {
        description?: string | null;
        /** A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself. */
        file?: {
          base64?: string | null;
          id?: string | null;
          /** Found from the file itself when left out. */
          mime?: string | null;
          /** The file name people see. */
          name?: string | null;
          url?: string | null;
        } | null;
        footer?: string | null;
        /** The business that owns the catalog. */
        owner: string;
        text?: string | null;
        title: string;
        type: "catalog";
      } | {
        currency?: string | null;
        /** How many products. */
        items?: number | null;
        /** The id of the order. */
        order: string;
        /** The business that sells them. */
        seller?: string | null;
        text?: string | null;
        title?: string | null;
        /** Opens the order. WhatsApp makes it together with the id. */
        token: string;
        /** The total times 1000. */
        total_1000?: number | null;
        type: "order";
      } | {
        bill: {
          /** Three letters, such as `BRL`. */
          currency: string;
          /** Nothing has to be delivered. */
          digital?: boolean;
          discount?: number | null;
          items: Array<{
            /** Your own code of the product. */
            code?: string | null;
            name: string;
            /** For one piece. */
            price: number;
            quantity?: number;
            /** Lower than the price, which is then shown crossed out. */
            sale_price?: number | null;
          }>;
          /** The ways to pay. Without one the bill only shows what was ordered. */
          pay?: Array<{
            key: string;
            /** What a Pix key is. */
            key_type: "cpf" | "cnpj" | "email" | "phone" | "random";
            /** Who gets the money, as people see it. */
            name: string;
            type: "pix";
          } | {
            code: string;
            key: string;
            /** What a Pix key is. */
            key_type: "cpf" | "cnpj" | "email" | "phone" | "random";
            name: string;
            type: "pix_code";
          } | {
            type: "link";
            url: string;
          } | {
            number: string;
            type: "boleto";
          } | {
            settings: unknown;
            type: "other";
          }>;
          /** Your own number of the order. `messages.send_order_status` names it again. */
          reference: string;
          shipping?: number | null;
          tax?: number | null;
        };
        /** An image above it. */
        file?: {
          base64?: string | null;
          id?: string | null;
          /** Found from the file itself when left out. */
          mime?: string | null;
          /** The file name people see. */
          name?: string | null;
          url?: string | null;
        } | null;
        footer?: string | null;
        text: string;
        type: "bill";
      } | {
        footer?: string | null;
        /** Why, such as the reason it was cancelled. */
        note?: string | null;
        /** The `reference` of the bill. */
        reference: string;
        /** How far an order is. */
        status: "pending" | "processing" | "partially_shipped" | "shipped" | "completed" | "canceled";
        text: string;
        type: "order_status";
      } | {
        /** A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself. */
        file: {
          base64?: string | null;
          id?: string | null;
          /** Found from the file itself when left out. */
          mime?: string | null;
          /** The file name people see. */
          name?: string | null;
          url?: string | null;
        };
        note?: string | null;
        /** Your own number of the invoice. */
        token?: string | null;
        type: "invoice";
      } | {
        amount: number;
        /** Three letters, such as `INR`. */
        currency: string;
        /** Unix time in seconds. */
        expires_at?: number | null;
        note?: string | null;
        type: "payment_request";
      } | {
        /** Set when it was called off, which `messages.call_off` does. */
        canceled?: boolean;
        /** Unix time in seconds. */
        starts_at: number;
        title: string;
        type: "scheduled_call";
        video?: boolean;
      } | {
        caption?: string | null;
        /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
        channel: string;
        name: string;
        /** The picture on the card. */
        picture?: {
          base64?: string | null;
          id?: string | null;
          /** Found from the file itself when left out. */
          mime?: string | null;
          /** The file name people see. */
          name?: string | null;
          url?: string | null;
        } | null;
        type: "channel_invite";
      } | {
        /** Such as `{"extendedTextMessage": {"text": "Hello"}}`. Bytes are base64. It goes out as it is, without mentions or an answer added. */
        message: unknown;
        type: "raw";
      } | {
        caption?: string | null;
        /** The code at the end of the invite link, or the one a group operation returned for this person. */
        code: string;
        expires_at?: number | null;
        /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
        group: string;
        name: string;
        type: "group_invite";
      } | {
        caption?: string | null;
        /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
        channel: string;
        expires_at?: number | null;
        name: string;
        type: "channel_admin_invite";
      } | {
        /** 2 to 30 images or videos. */
        items: Array<{
          caption?: string | null;
          /** An image or a video. */
          file: {
            base64?: string | null;
            id?: string | null;
            /** Found from the file itself when left out. */
            mime?: string | null;
            /** The file name people see. */
            name?: string | null;
            url?: string | null;
          };
        }>;
        type: "album";
      } | {
        type: "phone_request";
      } | {
        footer?: string | null;
        text: string;
        type: "location_request";
      } | {
        /** What fills the blanks, in Meta's own form: `[{"type": "body", "parameters": [{"type": "text", "text": "Ben"}]}]`. */
        components?: Array<unknown>;
        /** The language of the template as Meta writes it, such as `id` or `en_US`. */
        language: string;
        name: string;
        type: "template";
      } | {
        /** The text on the button that opens the form. */
        button: string;
        /** What the first screen gets to show. */
        data?: unknown;
        /** Send a flow that is not published yet, to try it. */
        draft?: boolean;
        /** The id of the flow, or its name. */
        flow: string;
        footer?: string | null;
        /** The first screen. Without it, the endpoint of the flow is asked. */
        screen?: string | null;
        text: string;
        title?: string | null;
        /** Your own word for this one form. It comes back with the answers. */
        token?: string | null;
        type: "flow";
      } | {
        kind: string;
        text?: string | null;
        type: "other";
      } | {
        reason: string;
        type: "unreadable";
      } | {
        description?: string | null;
        /** Where it was picked: `list`, `buttons`, `template` or `interactive`. */
        from?: string;
        id: string;
        text: string;
        type: "choice";
      };
      /** It cannot wait, such as a login code: it goes out at night too, and another way while the number is restricted. */
      important?: boolean;
      /** What you call it in lists. */
      name?: string | null;
      /** What tells one call from another, such as `{{id}}`. The same value sends once, as long as its message is kept. */
      once_by?: string | null;
      /** Sends only when each of these fields has this value, such as `{"status": "paid"}`. */
      only_when?: Record<string, string>;
      /** Refuses every call that is not signed with it: HMAC-SHA256 of the body, in hex or base64. A secret that starts with `whsec_` or `v1,whsec_` needs no header, because Supabase, Clerk and others all sign the same way with it. */
      secret?: string | null;
      /** The header with the signature, such as `X-Shopify-Hmac-Sha256`, `X-WC-Webhook-Signature` or `X-Hub-Signature-256`. */
      signature_header?: string | null;
      /** Who gets the message: a phone number, a group, or a place such as `{{customer.phone}}`. A place gives a phone number with its country code, and never a group. */
      to?: string;
    }, options?: Options): Promise<Incoming>;
  };
  keys: {
    /** Change the name, permissions, devices, end, limits, addresses or pace of an API key. Its secret stays. */
    change(input: {
      /** The id of the key, from `keys.list`. It is not the key itself. */
      id: string;
    } & {
      /** An empty list means all addresses. */
      addresses?: Array<string> | null;
      /** An empty list means all devices. */
      devices?: Array<string> | null;
      /** Unix time in seconds. 0 takes the end away. */
      expires_at?: number | null;
      /** An empty object takes the limits away. */
      limits?: {
        /** Each message waits until a person approves it. */
        approval?: boolean;
        /** The only hours in which it may send. */
        hours?: {
          /** 0 or 7 is Sunday, 6 is Saturday. Every day when left out. */
          days?: Array<number>;
          /** Such as `09:00`. */
          from: string;
          /** Turns it around: every time but these hours. For an away message. */
          outside?: boolean;
          /** Such as `Europe/London`. */
          timezone: string;
          /** Such as `17:00`. Earlier than `from` means the next morning. */
          until: string;
        } | null;
        /** At most this many messages in 24 hours. */
        messages_per_day?: number | null;
        /** The only people and groups this key may write to. Everyone when left out. */
        only_to?: Array<string>;
      } | null;
      /** Everything that is left out stays as it is. */
      name?: string | null;
      /** What the key may do from now on. */
      permissions?: Array<"read" | "send" | "manage" | "privacy" | "delete" | "session" | "admin" | "files"> | null;
      /** So many requests a minute at most. 0 takes the limit away. */
      requests_per_minute?: number | null;
    }, options?: Options): Promise<Key>;
    /** Create an API key with its own permissions and devices. */
    create(input: CreateKey, options?: Options): Promise<NewKey>;
    /** List the API keys. Their secrets are not stored. */
    list(input?: Record<string, never>, options?: Options): Promise<Array<Key>>;
    /** Revoke an API key. It stops working at once. */
    revoke(input: {
      /** The id of the key, from `keys.list`. It is not the key itself. */
      id: string;
    }, options?: Options): Promise<Done>;
  };
  labels: {
    /** Put a label on a chat. */
    add(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the label, from `labels.list`. */
      label: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      chat: string;
    }, options?: Options): Promise<Done>;
    /** Put a label on one message. */
    addMessage(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the label, from `labels.list`. */
      label: string;
      /** The id of the message, from the answer to sending it or from an event. */
      id: string;
    }, options?: Options): Promise<Done>;
    /** Delete a label. */
    delete(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the label, from `labels.list`. */
      label: string;
    }, options?: Options): Promise<Done>;
    /** List the labels and the chats that carry them. */
    list(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    }, options?: Options): Promise<Array<Label>>;
    /** Create a label, or change the one with this id. */
    save(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the label, from `labels.list`. */
      label: string;
    } & {
      /** One of WhatsApp's 20 colours, 0 to 19. Left out, a label keeps the one it has. */
      color?: number | null;
      /** The name of the label. */
      name: string;
    }, options?: Options): Promise<Done>;
    /** Take a label off a chat. */
    take(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the label, from `labels.list`. */
      label: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      chat: string;
    }, options?: Options): Promise<Done>;
    /** Take a label off one message. */
    takeMessage(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the label, from `labels.list`. */
      label: string;
      /** The id of the message, from the answer to sending it or from an event. */
      id: string;
    }, options?: Options): Promise<Done>;
  };
  media: {
    /** Make a file fit for WhatsApp without sending it, such as any sound into a voice message. `server.info` says whether sound and video work here. */
    convert(input: Convert, options?: Options): Promise<Ready>;
    /** Delete a stored file for good. The messages that hold it stay, without it. */
    delete(input: {
      /** The id of the stored file, from `media.upload` or from a message. */
      id: string;
    }, options?: Options): Promise<Done>;
    /** Download a stored file. */
    get(input: {
      /** The id of the stored file, from `media.upload` or from a message. */
      id: string;
    }, options?: Options): Promise<Response>;
    /** Store a file once and use its id in later requests. */
    upload(input: Upload, options?: Options): Promise<Stored>;
  };
  messages: {
    /** Answer an invitation to an event. */
    answerEvent(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the message, from the answer to sending it or from an event. */
      id: string;
    } & {
      /** Whether this number comes, does not, or may. */
      answer: "going" | "not_going" | "maybe";
      /** How many people come along, when the event allows that. */
      guests?: number | null;
    }, options?: Options): Promise<Sent>;
    /** Say no to a request for money, or take back your own. */
    answerPayment(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the message, from the answer to sending it or from an event. */
      id: string;
    } & {
      /** `decline` says no to somebody's request, `cancel` takes back your own. */
      answer: "decline" | "cancel";
    }, options?: Options): Promise<Sent>;
    /** Send a message that waits for a person. */
    approve(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the message, from the answer to sending it or from an event. */
      id: string;
    }, options?: Options): Promise<Message>;
    /** Ask your phone for a message that could not be read here. Its words take the place of the empty one when they come. */
    askAgain(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the message, from the answer to sending it or from an event. */
      id: string;
    }, options?: Options): Promise<Done>;
    /** Call off an event or a planned call that this number sent. Everybody in the chat sees it. */
    callOff(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the message, from the answer to sending it or from an event. */
      id: string;
    }, options?: Options): Promise<Sent>;
    /** Take back a message that is still waiting to be sent. */
    cancel(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the message, from the answer to sending it or from an event. */
      id: string;
    }, options?: Options): Promise<Message>;
    /** Comment on a post in the announcement group of a community. */
    comment(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the message, from the answer to sending it or from an event. */
      id: string;
    } & {
      /** The words above the buttons, the cards or the list. */
      text: string;
    }, options?: Options): Promise<Sent>;
    /** Delete a message on the devices of this number only. */
    deleteForMe(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the message, from the answer to sending it or from an event. */
      id: string;
    } & {
      /** The files stay on the phone. Only the messages go. */
      keep_media?: boolean;
    }, options?: Options): Promise<Done>;
    /** Change the text of a sent message. WhatsApp allows this for 15 minutes, and for 30 days in a channel. */
    edit(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the message, from the answer to sending it or from an event. */
      id: string;
    } & {
      /** Mention everyone in the group. */
      mention_all?: boolean;
      /** People to mention, as in a new message. Left out, those of the message stay whose number is still in the text. */
      mentions?: Array<string> | null;
      /** The new words. They replace the old ones. */
      text: string;
    }, options?: Options): Promise<Sent>;
    /** List or search the messages of all your devices at once, newest first. */
    everywhere(input?: {
      /** Continue from `next_before` of the page you have. */
      before?: number | null;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      chat?: string | null;
      /** Also count all messages that fit. */
      count?: boolean;
      /** Only messages this number sent, or only messages it received. */
      from_me?: boolean | null;
      /** Only these kinds, such as `text`, `image`, `video`, `voice`, `document`, `location`, `contact` or `poll`. */
      kinds?: Array<string>;
      /** 1 to 200, 50 when left out. */
      limit?: number | null;
      /** Skip this many. `before` is faster on long lists. */
      offset?: number;
      /** Words in the text. */
      query?: string | null;
      /** Only what this person wrote, in a group for example. */
      sender?: string | null;
      /** Unix seconds. */
      since?: number | null;
      /** Only starred messages. */
      starred?: boolean;
      /** Only messages this number sent that got exactly this far. */
      state?: "failed" | "queued" | "sending" | "accepted" | "delivered" | "read" | null;
      /** Unix seconds. */
      until?: number | null;
      /** Only pictures, videos, sounds, documents and stickers. */
      with_files?: boolean;
      /** Only messages with a link in them. */
      with_links?: boolean;
    }, options?: Options): Promise<Found>;
    /** Download the file of a message. */
    file(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the message, from the answer to sending it or from an event. */
      id: string;
    }, options?: Options): Promise<Response>;
    /** Make a link to the file of a message that works for a while without a key. */
    fileLink(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the message, from the answer to sending it or from an event. */
      id: string;
    } & {
      /** How long the link works: 1 to 10080, a day when left out. */
      minutes?: number | null;
    }, options?: Options): Promise<FileLink>;
    /** Forward a message with its files to another chat. */
    forward(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the message, from the answer to sending it or from an event. */
      id: string;
    } & {
      /** Do not wait for the sending hours of the device. */
      any_hour?: boolean;
      /** Your own data about the new message. */
      metadata?: unknown;
      /** Phone number with country code, a username such as `@demo`, or the address of a group or channel. */
      to: string;
      /** Wait up to this many seconds for WhatsApp's answer. */
      wait_seconds?: number;
    }, options?: Options): Promise<Message>;
    /** Read one message and how far it got. */
    get(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the message, from the answer to sending it or from an event. */
      id: string;
    }, options?: Options): Promise<Message>;
    /** List messages, newest first, of one chat or of all, with filters and search. */
    list(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** Continue from `next_before` of the page you have. */
      before?: number | null;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      chat?: string | null;
      /** Also count all messages that fit. */
      count?: boolean;
      /** Only messages this number sent, or only messages it received. */
      from_me?: boolean | null;
      /** Only these kinds, such as `text`, `image`, `video`, `voice`, `document`, `location`, `contact` or `poll`. */
      kinds?: Array<string>;
      /** 1 to 200, 50 when left out. */
      limit?: number | null;
      /** Skip this many. `before` is faster on long lists. */
      offset?: number;
      /** Words in the text. */
      query?: string | null;
      /** Only what this person wrote, in a group for example. */
      sender?: string | null;
      /** Unix seconds. */
      since?: number | null;
      /** Only starred messages. */
      starred?: boolean;
      /** Only messages this number sent that got exactly this far. */
      state?: "failed" | "queued" | "sending" | "accepted" | "delivered" | "read" | null;
      /** Unix seconds. */
      until?: number | null;
      /** Only pictures, videos, sounds, documents and stickers. */
      with_files?: boolean;
      /** Only messages with a link in them. */
      with_links?: boolean;
    }, options?: Options): Promise<Found>;
    /** Make a message id before you send. Give it as `id` to a send operation, and your own records know the message first. */
    newId(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    }, options?: Options): Promise<NewId>;
    /** Read what somebody ordered with a message: each product with its price, and the sum. */
    order(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the message, from the answer to sending it or from an event. */
      id: string;
    }, options?: Options): Promise<Order>;
    /** Pin a message in its chat for everyone. */
    pin(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the message, from the answer to sending it or from an event. */
      id: string;
    } & {
      /** 86400, 604800 or 2592000. One week when left out. */
      seconds?: number | null;
    }, options?: Options): Promise<Sent>;
    /** Plan a call that people can say yes to. `messages.call_off` takes it back. */
    planCall(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & SendScheduledCall, options?: Options): Promise<Message>;
    /** Tell the sender that a voice note was played. */
    played(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the message, from the answer to sending it or from an event. */
      id: string;
    }, options?: Options): Promise<Done>;
    /** Write to a practice number as one of its people, to try your webhook or bot without a phone. Real numbers refuse it. */
    practice(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & RelayMessage, options?: Options): Promise<RelayTaken>;
    /** Press a button or choose a row in a message that came in, as a person would. */
    press(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the message, from the answer to sending it or from an event. */
      id: string;
    } & {
      /** The id or the text of the button or the row. */
      option: string;
      /** Wait up to this many seconds for WhatsApp's answer. */
      wait_seconds?: number;
    }, options?: Options): Promise<Message>;
    /** Read a message in WhatsApp's own form, with everything in it that no other field shows. */
    raw(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the message, from the answer to sending it or from an event. */
      id: string;
    }, options?: Options): Promise<Whole>;
    /** React to a message with an emoji. */
    react(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the message, from the answer to sending it or from an event. */
      id: string;
    } & {
      /** One emoji. Empty takes your reaction back. */
      emoji: string;
    }, options?: Options): Promise<Sent>;
    /** List who reacted to a message and with what. */
    reactions(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the message, from the answer to sending it or from an event. */
      id: string;
    }, options?: Options): Promise<Array<Reaction>>;
    /** Send the read receipt of a received message. */
    read(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the message, from the answer to sending it or from an event. */
      id: string;
    }, options?: Options): Promise<Done>;
    /** List who got, read and played a sent message, with the times. For a status these are its viewers. */
    receipts(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the message, from the answer to sending it or from an event. */
      id: string;
    }, options?: Options): Promise<Readers>;
    /** End a message that waits for a person, so that it is never sent. */
    refuse(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the message, from the answer to sending it or from an event. */
      id: string;
    } & {
      /** For whoever wrote it. The answer of the API and the webhook carry it. */
      reason?: string | null;
    }, options?: Options): Promise<Message>;
    /** Report one message or status to WhatsApp. `groups.report` tells the admins of a group instead. */
    report(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the message, from the answer to sending it or from an event. */
      id: string;
    }, options?: Options): Promise<Done>;
    /** Ask where somebody is, with a button that sends their location. */
    requestLocation(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & SendLocationRequest, options?: Options): Promise<Message>;
    /** Ask for money with WhatsApp's own payment request, in countries where WhatsApp can pay. */
    requestPayment(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & SendPaymentRequest, options?: Options): Promise<Message>;
    /** Ask a person who hides their number to share it. */
    requestPhone(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & SendPhoneRequest, options?: Options): Promise<Message>;
    /** Delete a message for everyone. Group admins can delete messages of others. */
    revoke(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the message, from the answer to sending it or from an event. */
      id: string;
    }, options?: Options): Promise<Sent>;
    /** Find messages by their words, in one chat or in all. */
    search(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** Continue from `next_before` of the page you have. */
      before?: number | null;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      chat?: string | null;
      /** 1 to 200, 50 when left out. */
      limit?: number | null;
      /** Words from the message. The beginning of a word is enough. */
      query: string;
    }, options?: Options): Promise<Hits>;
    /** Send a message of any kind. `type` says which one. */
    send(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & SendAny, options?: Options): Promise<Message>;
    /** Send several images and videos as one album. */
    sendAlbum(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & SendAlbum, options?: Options): Promise<Message>;
    /** Send an audio file. */
    sendAudio(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & SendAudio, options?: Options): Promise<Message>;
    /** Send a bill with its products, the total, and how to pay it. */
    sendBill(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & SendBill, options?: Options): Promise<Message>;
    /** Send a text with buttons, and an image or video above it if you like. */
    sendButtons(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & SendButtons, options?: Options): Promise<Message>;
    /** Send cards that people swipe through. */
    sendCarousel(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & SendCarousel, options?: Options): Promise<Message>;
    /** Send the whole catalog of a business. */
    sendCatalog(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & SendCatalog, options?: Options): Promise<Message>;
    /** Send somebody the invitation to run a channel with you, made by `channels.invite_admin`. */
    sendChannelAdminInvite(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & SendChannelAdminInvite, options?: Options): Promise<Message>;
    /** Send a card that invites people to follow a channel. */
    sendChannelInvite(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & SendChannelInvite, options?: Options): Promise<Message>;
    /** Send one or more contacts. */
    sendContacts(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & SendContacts, options?: Options): Promise<Message>;
    /** Send any file as a document. */
    sendDocument(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & SendDocument, options?: Options): Promise<Message>;
    /** Send an event that people can answer. */
    sendEvent(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & SendEvent, options?: Options): Promise<Message>;
    /** Send a form of several screens (a WhatsApp Flow) with a button that opens it. Only a number on the official API can. */
    sendFlow(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & SendFlow, options?: Options): Promise<Message>;
    /** Send a short clip that plays in a loop without sound. GIF files are converted. */
    sendGif(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & SendGif, options?: Options): Promise<Message>;
    /** Send a private invitation to a group. */
    sendGroupInvite(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & SendGroupInvite, options?: Options): Promise<Message>;
    /** Send an image. */
    sendImage(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & SendImage, options?: Options): Promise<Message>;
    /** Send an invoice: an image or a PDF with a note, which phones show as a payment. */
    sendInvoice(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & SendInvoice, options?: Options): Promise<Message>;
    /** Send a link with a preview. What you leave out is read from the page. */
    sendLink(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & SendLink, options?: Options): Promise<Message>;
    /** Send a list that opens with a button. */
    sendList(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & SendList, options?: Options): Promise<Message>;
    /** Send a live location. */
    sendLiveLocation(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & SendLiveLocation, options?: Options): Promise<Message>;
    /** Send a place on the map. */
    sendLocation(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & SendLocation, options?: Options): Promise<Message>;
    /** Send an order that was put together in a catalog. `business.order` reads its products with `order` and `token`. */
    sendOrder(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & SendOrder, options?: Options): Promise<Message>;
    /** Tell how far an order is that you sent a bill for. */
    sendOrderStatus(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & SendOrderStatus, options?: Options): Promise<Message>;
    /** Send a poll. */
    sendPoll(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & SendPoll, options?: Options): Promise<Message>;
    /** Send a product of a WhatsApp catalog. */
    sendProduct(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & SendProduct, options?: Options): Promise<Message>;
    /** Send several products of a WhatsApp catalog in one message. */
    sendProducts(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & SendProducts, options?: Options): Promise<Message>;
    /** Send a quiz: a poll with one right answer. */
    sendQuiz(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & SendQuiz, options?: Options): Promise<Message>;
    /** Send anything WhatsApp can carry, written in the form of WhatsApp's own protocol. `messages.raw` shows the form of a message you have. */
    sendRaw(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & SendRaw, options?: Options): Promise<Message>;
    /** Send a sticker. Images, GIFs and short videos are converted. */
    sendSticker(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & SendSticker, options?: Options): Promise<Message>;
    /** Send a template that Meta approved, the only way to write first with a number on the official API. `cloud.templates` lists them. */
    sendTemplate(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & SendTemplate, options?: Options): Promise<Message>;
    /** Send a text message to a person, group or channel. */
    sendText(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & SendText, options?: Options): Promise<Message>;
    /** Send a video. */
    sendVideo(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & SendVideo, options?: Options): Promise<Message>;
    /** Send a round video note. */
    sendVideoNote(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & SendVideoNote, options?: Options): Promise<Message>;
    /** Send a voice note. Any audio file is converted. */
    sendVoice(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & SendVoice, options?: Options): Promise<Message>;
    /** Star a message. */
    star(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the message, from the answer to sending it or from an event. */
      id: string;
    }, options?: Options): Promise<Done>;
    /** Read every step of a message with its time, what your webhooks were told, and what you can do now. */
    story(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the message, from the answer to sending it or from an event. */
      id: string;
    }, options?: Options): Promise<Story>;
    /** Unpin a message. */
    unpin(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the message, from the answer to sending it or from an event. */
      id: string;
    }, options?: Options): Promise<Sent>;
    /** Take a reaction back. */
    unreact(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the message, from the answer to sending it or from an event. */
      id: string;
    }, options?: Options): Promise<Sent>;
    /** Remove the star from a message. */
    unstar(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the message, from the answer to sending it or from an event. */
      id: string;
    }, options?: Options): Promise<Done>;
    /** Vote in a poll or a quiz. The options replace an earlier vote. */
    vote(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the message, from the answer to sending it or from an event. */
      id: string;
    } & {
      /** The answers, written exactly like in the poll. None takes the vote back. */
      options: Array<string>;
    }, options?: Options): Promise<Sent>;
    /** Count the votes of a poll or quiz, or the answers to an event. */
    votes(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the message, from the answer to sending it or from an event. */
      id: string;
    }, options?: Options): Promise<Array<Tally>>;
    /** List the messages that wait until a person approves them, the oldest first. */
    waiting(input?: Record<string, never>, options?: Options): Promise<Array<Waiting>>;
    /** Write down what somebody says in a voice message or a video. The words stay with the message, as `transcript` in its metadata. */
    words(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the message, from the answer to sending it or from an event. */
      id: string;
    } & {
      /** The language that is spoken, such as `id`. Found by itself when left out. */
      language?: string | null;
    }, options?: Options): Promise<Words>;
  };
  optOuts: {
    /** Leave a person out of every blast. */
    add(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      contact: string;
    }, options?: Options): Promise<Done>;
    /** List the people who get no blasts. */
    list(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    }, options?: Options): Promise<Array<OptOut>>;
    /** Let a person get blasts again. Only do this when they agreed. */
    remove(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      contact: string;
    }, options?: Options): Promise<Done>;
  };
  plugins: {
    /** List the plugins that come with WavePost, with the settings each one has. */
    catalog(input?: Record<string, never>, options?: Options): Promise<Array<PluginHead>>;
    /** Remove a plugin with everything it kept. */
    delete(input: {
      /** The id of the plugin, from `plugins.list`. */
      id: string;
    }, options?: Options): Promise<Done>;
    /** Read one plugin with its source. */
    get(input: {
      /** The id of the plugin, from `plugins.list`. */
      id: string;
    }, options?: Options): Promise<WithSource>;
    /** Install a plugin from the catalog or from its source. An id that is there already gets the new source and keeps its settings. */
    install(input?: InstallPlugin, options?: Options): Promise<Plugin>;
    /** List the plugins, and how each one does. */
    list(input?: Record<string, never>, options?: Options): Promise<Array<Plugin>>;
    /** Read the last lines a plugin wrote, and how many events it missed. */
    log(input: {
      /** The id of the plugin, from `plugins.list`. */
      id: string;
    }, options?: Options): Promise<PluginLog>;
    /** Change the settings, the permissions or the device of a plugin, pause it, or let it go on. */
    update(input: {
      /** The id of the plugin, from `plugins.list`. */
      id: string;
    } & {
      /** The only device it hears and uses. `*` for all of them. */
      device?: string | null;
      /** The webhook stays and gets nothing. */
      paused?: boolean | null;
      /** What it may do from now on. Left out, this stays as it is. */
      permissions?: Array<"read" | "send" | "manage" | "privacy" | "delete" | "session" | "admin" | "files"> | null;
      /** Only the settings you send change. `null` takes one away. */
      settings?: Record<string, unknown>;
    }, options?: Options): Promise<Plugin>;
  };
  privacy: {
    /** Change who can see or do one thing. */
    change(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** What it is about, such as the last time online or the picture. */
      setting: "last_seen" | "online" | "picture" | "about" | "group_add" | "read_receipts" | "calls" | "messages" | "stickers" | "defense";
    } & {
      /** Who may see it. */
      value: "everyone" | "contacts" | "nobody" | "contacts_except" | "chosen_contacts" | "chosen_list" | "same_as_last_seen" | "known" | "off" | "on";
    }, options?: Options): Promise<Done>;
    /** Read who can see what of this number. */
    get(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    }, options?: Options): Promise<Privacy>;
    /** Choose whether the phone and all linked devices of this number make previews of links. */
    linkPreviews(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & PrivacyLinkPreviews, options?: Options): Promise<Done>;
    /** Set the timer that new chats begin with. 0 lets messages stay. */
    newChatsDisappear(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & PrivacyNewChats, options?: Options): Promise<Done>;
  };
  profile: {
    /** List the phone and the programs that are linked to this number. WhatsApp tells their numbers, not their names. */
    devices(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    }, options?: Options): Promise<Array<LinkedDevice>>;
    /** Show this number as online or offline. While it is online, its phone stays silent for new messages. */
    presence(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & ProfilePresence, options?: Options): Promise<Done>;
    /** Remove the short text status. */
    removeNote(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    }, options?: Options): Promise<Done>;
    /** Remove the profile picture. */
    removePicture(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    }, options?: Options): Promise<Done>;
    /** Change the about text. */
    setAbout(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & ProfileSetAbout, options?: Options): Promise<Done>;
    /** Change the name other people see. */
    setName(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & ProfileSetName, options?: Options): Promise<Done>;
    /** Set a short text status with an emoji that can end by itself. */
    setNote(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & ProfileSetNote, options?: Options): Promise<Done>;
    /** Change the profile picture. */
    setPicture(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & ProfileSetPicture, options?: Options): Promise<Done>;
  };
  proxies: {
    /** Add a proxy to the shared list. Some numbers move to it, and all others keep theirs. */
    add(input: AddProxy, options?: Options): Promise<Listed>;
    /** Give a proxy of the shared list another address. */
    change(input: {
      /** The id of the proxy, from `proxies.list`. */
      proxy: string;
    } & {
      /** The new address. The numbers of the old one move here. */
      address: string;
      /** So many numbers go through it at most. Left out, there is no limit. */
      most?: number | null;
    }, options?: Options): Promise<Listed>;
    /** List the proxies your numbers share, and which number goes through which. */
    list(input?: Record<string, never>, options?: Options): Promise<Array<Listed>>;
    /** Take a proxy off the shared list. Its numbers move to the others. */
    remove(input: {
      /** The id of the proxy, from `proxies.list`. */
      proxy: string;
    }, options?: Options): Promise<Done>;
    /** Try a proxy: whether WhatsApp can be reached through it, from which address it leaves, and in which country. */
    test(input: {
      /** The id of the proxy, from `proxies.list`. */
      proxy: string;
    }, options?: Options): Promise<ProxyTried>;
  };
  quickReplies: {
    /** Delete a quick reply. */
    delete(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the quick reply, from `quick_replies.list`. */
      id: string;
    }, options?: Options): Promise<Done>;
    /** Save a quick reply that also appears in WhatsApp Business. */
    save(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the quick reply, from `quick_replies.list`. */
      id: string;
    } & {
      /** Other words that find it in the app. */
      keywords?: Array<string>;
      /** The words it writes. */
      message: string;
      /** What you type after `/`. */
      shortcut: string;
    }, options?: Options): Promise<Done>;
  };
  relay: {
    /** Hand the messages of a device to a program of yours in place of a linked phone, for a web chat, SMS or any other way to people. */
    connect(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & RelayWish, options?: Options): Promise<Relay>;
    /** Stop handing the messages of a device to a program. Its chats stay, and it can be linked to a phone afterwards. */
    disconnect(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    }, options?: Options): Promise<Done>;
    /** Read which program carries the messages of a device. */
    get(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    }, options?: Options): Promise<Relay>;
    /** Your program hands in a message that somebody wrote. Webhooks, bots and Chatwoot get it like one from WhatsApp. */
    receive(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & RelayMessage, options?: Options): Promise<RelayTaken>;
    /** Your program tells that messages were delivered, read or played, or that they failed. */
    status(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & RelayStatus, options?: Options): Promise<Done>;
  };
  rules: {
    /** Answer, react, label or forward by itself when a message fits. */
    create(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & Wish2, options?: Options): Promise<Rule>;
    /** Remove a rule. */
    delete(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the rule, from `rules.list`. */
      id: string;
    }, options?: Options): Promise<Done>;
    /** Read one rule. */
    get(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the rule, from `rules.list`. */
      id: string;
    }, options?: Options): Promise<Rule>;
    /** List the automatic answers of a device. */
    list(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    }, options?: Options): Promise<Array<Rule>>;
    /** See which automatic answer a text would get, and why the others stay quiet. Nothing goes to WhatsApp. */
    test(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & Trial, options?: Options): Promise<Array<Tried>>;
    /** Change a rule. Only the fields you send change. */
    update(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      id: string;
    } & {
      /** Where the rule counts: `direct` for chats with one person, `groups` or `everywhere`. */
      chats?: "direct" | "groups" | "everywhere";
      /** The same person sets this rule off once in this time. 60 when left out, so two robots cannot chat for ever. */
      cooldown_seconds?: number | null;
      /** Only the first message a person ever sends, for a welcome. */
      first_only?: boolean;
      /** Start this follow-up for the person. Nothing changes for somebody who is in the middle of it. */
      follow_up?: string | null;
      /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
      forward_to?: string | null;
      /** Only messages from these people. */
      from?: Array<string>;
      /** Try the rules after this one too. */
      go_on?: boolean;
      /** Opening hours on the clock of a place. */
      hours?: {
        /** 0 or 7 is Sunday, 6 is Saturday. Every day when left out. */
        days?: Array<number>;
        /** Such as `09:00`. */
        from: string;
        /** Turns it around: every time but these hours. For an away message. */
        outside?: boolean;
        /** Such as `Europe/London`. */
        timezone: string;
        /** Such as `17:00`. Earlier than `from` means the next morning. */
        until: string;
      } | null;
      /** Only messages of these kinds, such as `voice` or `image`. Every kind when left out. */
      kinds?: Array<string>;
      /** Put this label on the chat. */
      label?: string | null;
      /** The message is marked as read. */
      mark_read?: boolean;
      /** `contains` one of the words, is `exact` one of them, `starts_with` one, or fits a `pattern`, a regular expression. */
      match?: "starts_with" | "contains" | "exact" | "pattern";
      /** So many automatic answers one chat gets in an hour, and three times as many in a day. After that the rule is quiet there, because another robot is probably answering it. 20 when left out, 0 means no limit. */
      most_answers_per_hour?: number | null;
      /** What you call the rule in lists. */
      name?: string;
      /** The rule stays and does nothing. */
      paused?: boolean;
      /** Quote the message in the reply. */
      quote?: boolean;
      /** An emoji the message gets. */
      react?: string | null;
      /** `{{name}}`, `{{phone}}` and `{{text}}` are filled in. */
      reply?: {
        /** Show a preview of the first link in the text. */
        link_preview?: boolean;
        text: string;
        type: "text";
      } | {
        description?: string | null;
        /** A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself. */
        picture?: {
          base64?: string | null;
          id?: string | null;
          /** Found from the file itself when left out. */
          mime?: string | null;
          /** The file name people see. */
          name?: string | null;
          url?: string | null;
        } | null;
        /** Text above the link. */
        text?: string | null;
        title?: string | null;
        type: "link";
        url: string;
      } | {
        caption?: string | null;
        /** Shrink it to 1600 pixels first, like the phone app does. */
        compress?: boolean;
        /** A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself. */
        file: {
          base64?: string | null;
          id?: string | null;
          /** Found from the file itself when left out. */
          mime?: string | null;
          /** The file name people see. */
          name?: string | null;
          url?: string | null;
        };
        type: "image";
        view_once?: boolean;
      } | {
        caption?: string | null;
        /** Shrink it to 1280 pixels first, like the phone app does. */
        compress?: boolean;
        /** A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself. */
        file: {
          base64?: string | null;
          id?: string | null;
          /** Found from the file itself when left out. */
          mime?: string | null;
          /** The file name people see. */
          name?: string | null;
          url?: string | null;
        };
        type: "video";
        view_once?: boolean;
      } | {
        caption?: string | null;
        /** A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself. */
        file: {
          base64?: string | null;
          id?: string | null;
          /** Found from the file itself when left out. */
          mime?: string | null;
          /** The file name people see. */
          name?: string | null;
          url?: string | null;
        };
        type: "gif";
      } | {
        /** A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself. */
        file: {
          base64?: string | null;
          id?: string | null;
          /** Found from the file itself when left out. */
          mime?: string | null;
          /** The file name people see. */
          name?: string | null;
          url?: string | null;
        };
        type: "video_note";
      } | {
        /** A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself. */
        file: {
          base64?: string | null;
          id?: string | null;
          /** Found from the file itself when left out. */
          mime?: string | null;
          /** The file name people see. */
          name?: string | null;
          url?: string | null;
        };
        type: "voice";
        view_once?: boolean;
      } | {
        /** A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself. */
        file: {
          base64?: string | null;
          id?: string | null;
          /** Found from the file itself when left out. */
          mime?: string | null;
          /** The file name people see. */
          name?: string | null;
          url?: string | null;
        };
        type: "audio";
      } | {
        caption?: string | null;
        /** A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself. */
        file: {
          base64?: string | null;
          id?: string | null;
          /** Found from the file itself when left out. */
          mime?: string | null;
          /** The file name people see. */
          name?: string | null;
          url?: string | null;
        };
        type: "document";
      } | {
        /** A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself. */
        file: {
          base64?: string | null;
          id?: string | null;
          /** Found from the file itself when left out. */
          mime?: string | null;
          /** The file name people see. */
          name?: string | null;
          url?: string | null;
        };
        type: "sticker";
      } | {
        address?: string | null;
        latitude: number;
        longitude: number;
        name?: string | null;
        /** Shown on the message in place of the map. */
        picture?: {
          base64?: string | null;
          id?: string | null;
          /** Found from the file itself when left out. */
          mime?: string | null;
          /** The file name people see. */
          name?: string | null;
          url?: string | null;
        } | null;
        type: "location";
        url?: string | null;
      } | {
        accuracy_meters?: number | null;
        caption?: string | null;
        /** Direction in degrees from north. */
        heading?: number | null;
        latitude: number;
        longitude: number;
        /** Shown on the message in place of the map. */
        picture?: {
          base64?: string | null;
          id?: string | null;
          /** Found from the file itself when left out. */
          mime?: string | null;
          /** The file name people see. */
          name?: string | null;
          url?: string | null;
        } | null;
        /** Counts up with every update of the same live location. */
        sequence?: number;
        /** Meters per second. */
        speed?: number | null;
        type: "live_location";
      } | {
        contacts: Array<{
          email?: string | null;
          name: string;
          organization?: string | null;
          /** Phone number with country code. The person can then be opened in WhatsApp with one tap. */
          phone?: string | null;
          url?: string | null;
          /** A complete vCard. It replaces the other fields. */
          vcard?: string | null;
        }>;
        type: "contacts";
      } | {
        /** How many answers one person may pick. One when left out. */
        choices?: number;
        /** When the voting ends, in seconds since 1970. A vote after it does not count. */
        ends_at?: number | null;
        /** The people in the chat do not see who voted for what. You still do. */
        hidden_voters?: boolean;
        /** 2 to 12 answers. */
        options: Array<string>;
        question: string;
        type: "poll";
      } | {
        /** The right answer, written exactly like in `options`. */
        correct: string;
        options: Array<string>;
        question: string;
        type: "quiz";
      } | {
        /** Set when it was called off, which `messages.call_off` does. */
        canceled?: boolean;
        description?: string | null;
        ends_at?: number | null;
        /** Let people bring guests. */
        extra_guests?: boolean;
        join_link?: string | null;
        name: string;
        place?: {
          address?: string | null;
          latitude: number;
          longitude: number;
          name?: string | null;
        } | null;
        /** Unix time in seconds. */
        starts_at: number;
        type: "event";
      } | {
        /** The text on the button that opens the list. */
        button: string;
        footer?: string | null;
        sections: Array<{
          rows: Array<{
            description?: string | null;
            /** Comes back in the webhook when someone picks this row. */
            id: string;
            title: string;
          }>;
          title?: string;
        }>;
        text: string;
        title?: string | null;
        type: "list";
      } | {
        buttons: Array<{
          id: string;
          text: string;
          type: "reply";
        } | {
          text: string;
          type: "url";
          url: string;
        } | {
          phone: string;
          text: string;
          type: "call";
        } | {
          code: string;
          text: string;
          type: "copy";
        } | {
          key: string;
          /** What a Pix key is. */
          key_type: "cpf" | "cnpj" | "email" | "phone" | "random";
          /** Who gets the money, as people see it. */
          name: string;
          type: "pix";
        } | {
          name: string;
          params: unknown;
          type: "other";
        }>;
        /** A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself. */
        file?: {
          base64?: string | null;
          id?: string | null;
          /** Found from the file itself when left out. */
          mime?: string | null;
          /** The file name people see. */
          name?: string | null;
          url?: string | null;
        } | null;
        footer?: string | null;
        text: string;
        title?: string | null;
        type: "buttons";
      } | {
        /** 2 to 10 cards. */
        cards: Array<{
          buttons: Array<{
            id: string;
            text: string;
            type: "reply";
          } | {
            text: string;
            type: "url";
            url: string;
          } | {
            phone: string;
            text: string;
            type: "call";
          } | {
            code: string;
            text: string;
            type: "copy";
          } | {
            key: string;
            /** What a Pix key is. */
            key_type: "cpf" | "cnpj" | "email" | "phone" | "random";
            /** Who gets the money, as people see it. */
            name: string;
            type: "pix";
          } | {
            name: string;
            params: unknown;
            type: "other";
          }>;
          /** An image or a video. */
          file: {
            base64?: string | null;
            id?: string | null;
            /** Found from the file itself when left out. */
            mime?: string | null;
            /** The file name people see. */
            name?: string | null;
            url?: string | null;
          };
          footer?: string | null;
          text: string;
          title?: string;
        }>;
        footer?: string | null;
        text: string;
        type: "carousel";
      } | {
        /** Three letters, such as `USD`. */
        currency?: string | null;
        description?: string | null;
        /** A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself. */
        file?: {
          base64?: string | null;
          id?: string | null;
          /** Found from the file itself when left out. */
          mime?: string | null;
          /** The file name people see. */
          name?: string | null;
          url?: string | null;
        } | null;
        footer?: string | null;
        /** The business that owns the catalog. */
        owner: string;
        price?: number | null;
        product_id: string;
        /** Lower than the price, which is then shown crossed out. */
        sale_price?: number | null;
        text?: string | null;
        title: string;
        type: "product";
        url?: string | null;
      } | {
        /** The text on the button that opens the list. */
        button: string;
        footer?: string | null;
        /** The business that owns the catalog. */
        owner: string;
        /** At most 30 products in all. The picture of the first one is on the message. */
        sections: Array<{
          /** The ids of the products, from `business.products`. */
          products: Array<string>;
          title?: string;
        }>;
        text: string;
        title?: string | null;
        type: "products";
      } | {
        description?: string | null;
        /** A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself. */
        file?: {
          base64?: string | null;
          id?: string | null;
          /** Found from the file itself when left out. */
          mime?: string | null;
          /** The file name people see. */
          name?: string | null;
          url?: string | null;
        } | null;
        footer?: string | null;
        /** The business that owns the catalog. */
        owner: string;
        text?: string | null;
        title: string;
        type: "catalog";
      } | {
        currency?: string | null;
        /** How many products. */
        items?: number | null;
        /** The id of the order. */
        order: string;
        /** The business that sells them. */
        seller?: string | null;
        text?: string | null;
        title?: string | null;
        /** Opens the order. WhatsApp makes it together with the id. */
        token: string;
        /** The total times 1000. */
        total_1000?: number | null;
        type: "order";
      } | {
        bill: {
          /** Three letters, such as `BRL`. */
          currency: string;
          /** Nothing has to be delivered. */
          digital?: boolean;
          discount?: number | null;
          items: Array<{
            /** Your own code of the product. */
            code?: string | null;
            name: string;
            /** For one piece. */
            price: number;
            quantity?: number;
            /** Lower than the price, which is then shown crossed out. */
            sale_price?: number | null;
          }>;
          /** The ways to pay. Without one the bill only shows what was ordered. */
          pay?: Array<{
            key: string;
            /** What a Pix key is. */
            key_type: "cpf" | "cnpj" | "email" | "phone" | "random";
            /** Who gets the money, as people see it. */
            name: string;
            type: "pix";
          } | {
            code: string;
            key: string;
            /** What a Pix key is. */
            key_type: "cpf" | "cnpj" | "email" | "phone" | "random";
            name: string;
            type: "pix_code";
          } | {
            type: "link";
            url: string;
          } | {
            number: string;
            type: "boleto";
          } | {
            settings: unknown;
            type: "other";
          }>;
          /** Your own number of the order. `messages.send_order_status` names it again. */
          reference: string;
          shipping?: number | null;
          tax?: number | null;
        };
        /** An image above it. */
        file?: {
          base64?: string | null;
          id?: string | null;
          /** Found from the file itself when left out. */
          mime?: string | null;
          /** The file name people see. */
          name?: string | null;
          url?: string | null;
        } | null;
        footer?: string | null;
        text: string;
        type: "bill";
      } | {
        footer?: string | null;
        /** Why, such as the reason it was cancelled. */
        note?: string | null;
        /** The `reference` of the bill. */
        reference: string;
        /** How far an order is. */
        status: "pending" | "processing" | "partially_shipped" | "shipped" | "completed" | "canceled";
        text: string;
        type: "order_status";
      } | {
        /** A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself. */
        file: {
          base64?: string | null;
          id?: string | null;
          /** Found from the file itself when left out. */
          mime?: string | null;
          /** The file name people see. */
          name?: string | null;
          url?: string | null;
        };
        note?: string | null;
        /** Your own number of the invoice. */
        token?: string | null;
        type: "invoice";
      } | {
        amount: number;
        /** Three letters, such as `INR`. */
        currency: string;
        /** Unix time in seconds. */
        expires_at?: number | null;
        note?: string | null;
        type: "payment_request";
      } | {
        /** Set when it was called off, which `messages.call_off` does. */
        canceled?: boolean;
        /** Unix time in seconds. */
        starts_at: number;
        title: string;
        type: "scheduled_call";
        video?: boolean;
      } | {
        caption?: string | null;
        /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
        channel: string;
        name: string;
        /** The picture on the card. */
        picture?: {
          base64?: string | null;
          id?: string | null;
          /** Found from the file itself when left out. */
          mime?: string | null;
          /** The file name people see. */
          name?: string | null;
          url?: string | null;
        } | null;
        type: "channel_invite";
      } | {
        /** Such as `{"extendedTextMessage": {"text": "Hello"}}`. Bytes are base64. It goes out as it is, without mentions or an answer added. */
        message: unknown;
        type: "raw";
      } | {
        caption?: string | null;
        /** The code at the end of the invite link, or the one a group operation returned for this person. */
        code: string;
        expires_at?: number | null;
        /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
        group: string;
        name: string;
        type: "group_invite";
      } | {
        caption?: string | null;
        /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
        channel: string;
        expires_at?: number | null;
        name: string;
        type: "channel_admin_invite";
      } | {
        /** 2 to 30 images or videos. */
        items: Array<{
          caption?: string | null;
          /** An image or a video. */
          file: {
            base64?: string | null;
            id?: string | null;
            /** Found from the file itself when left out. */
            mime?: string | null;
            /** The file name people see. */
            name?: string | null;
            url?: string | null;
          };
        }>;
        type: "album";
      } | {
        type: "phone_request";
      } | {
        footer?: string | null;
        text: string;
        type: "location_request";
      } | {
        /** What fills the blanks, in Meta's own form: `[{"type": "body", "parameters": [{"type": "text", "text": "Ben"}]}]`. */
        components?: Array<unknown>;
        /** The language of the template as Meta writes it, such as `id` or `en_US`. */
        language: string;
        name: string;
        type: "template";
      } | {
        /** The text on the button that opens the form. */
        button: string;
        /** What the first screen gets to show. */
        data?: unknown;
        /** Send a flow that is not published yet, to try it. */
        draft?: boolean;
        /** The id of the flow, or its name. */
        flow: string;
        footer?: string | null;
        /** The first screen. Without it, the endpoint of the flow is asked. */
        screen?: string | null;
        text: string;
        title?: string | null;
        /** Your own word for this one form. It comes back with the answers. */
        token?: string | null;
        type: "flow";
      } | {
        kind: string;
        text?: string | null;
        type: "other";
      } | {
        reason: string;
        type: "unreadable";
      } | {
        description?: string | null;
        /** Where it was picked: `list`, `buttons`, `template` or `interactive`. */
        from?: string;
        id: string;
        text: string;
        type: "choice";
      } | null;
      /** Show "typing" for this long before the reply. At most 30. */
      typing_seconds?: number;
      /** Upper and lower case count as the same. Empty means every message. */
      words?: Array<string>;
    }, options?: Options): Promise<Rule>;
  };
  schedules: {
    /** End a schedule for good. */
    cancel(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the schedule, from `schedules.list`. */
      id: string;
    }, options?: Options): Promise<Schedule>;
    /** Send a message later, or let a bot begin, once or every hour, day, week or month. */
    create(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & Plan, options?: Options): Promise<Schedule>;
    /** Read one schedule. */
    get(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the schedule, from `schedules.list`. */
      id: string;
    }, options?: Options): Promise<Schedule>;
    /** List the messages planned for later, the next one first. */
    list(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** Only schedules in this state. */
      status?: string | null;
    }, options?: Options): Promise<Array<Schedule>>;
    /** Pause a schedule. */
    pause(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the schedule, from `schedules.list`. */
      id: string;
    }, options?: Options): Promise<Schedule>;
    /** Continue a paused schedule. What it missed is not sent afterwards. */
    resume(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the schedule, from `schedules.list`. */
      id: string;
    }, options?: Options): Promise<Schedule>;
  };
  server: {
    /** Read who did what in the last 90 days: each request that changed something, its key, its address and how it ended. */
    audit(input?: {
      /** Continue from `next_before` of the page you have. */
      before?: number | null;
      /** Only what was done on this device. */
      device?: string | null;
      /** Only what was refused or failed. */
      failed?: boolean;
      /** The id of an API key, or `owner`. */
      key?: string | null;
      /** 1 to 1000, 100 when left out. */
      limit?: number | null;
      /** Such as `messages.send`, or `messages` for all of that area. */
      operation?: string | null;
      /** Unix seconds. */
      since?: number | null;
      /** Unix seconds. */
      until?: number | null;
    }, options?: Options): Promise<Page>;
    /** Change settings of the server. They are checked, kept in `settings.env` in its data folder, and count from its next start on. The answer shows every setting as it will be. */
    changeSettings(input: ChangeSettings, options?: Options): Promise<Array<Active>>;
    /** Read how the server is doing, in words: the disk, memory, faults, the bucket, the live copy and its version, and what to do about each. */
    health(input?: Record<string, never>, options?: Options): Promise<Condition>;
    /** Read the version and the limits of this server, and whether a newer version is out. */
    info(input?: Record<string, never>, options?: Options): Promise<ServerInfo>;
    /** Read the last 300 warnings and errors of this server, newest first. They are kept until it ends. */
    log(input?: Record<string, never>, options?: Options): Promise<Array<Line>>;
    /** Read what the server handled since its start, and the memory and disk it uses. */
    metrics(input?: Record<string, never>, options?: Options): Promise<Metrics>;
    /** End the program in order and start it again at once. Numbers are back within seconds, and nothing that waits is lost. */
    restart(input?: Record<string, never>, options?: Options): Promise<Done>;
    /** Read which settings the server was started with. A secret is only named. */
    settings(input?: Record<string, never>, options?: Options): Promise<Array<Active>>;
    /** Count the messages of all your devices: by day or hour, by kind, by hour of the day, and the busiest chats. */
    stats(input?: {
      /** Only this chat. For a group the answer also says who wrote most. */
      chat?: string | null;
      /** This many days, today included: 1 to 366, 30 when left out. */
      days?: number | null;
      /** One number per day, or per hour for at most 31 days. */
      each?: "day" | "hour";
      /** Such as `Europe/London`. Where a day begins depends on it. UTC when left out. */
      time_zone?: string | null;
    }, options?: Options): Promise<Stats>;
    /** Install the newest version and start it. It is fetched from our releases, its signature is checked, and it first opens a copy of your data. If it does not start, the version before goes on. Takes up to a few minutes, and numbers are away for seconds. */
    update(input?: Record<string, never>, options?: Options): Promise<Release>;
  };
  speech: {
    /** Speak a text into a file, to send as a voice message or to play in a call. It needs a speech server in the settings. */
    say(input: Say, options?: Options): Promise<Ready>;
    /** List the voices of the speech server. */
    voices(input?: Record<string, never>, options?: Options): Promise<Array<Voice>>;
  };
  status: {
    /** Delete a status update for everyone who can see it. */
    delete(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the message, from the answer to sending it or from an event. */
      id: string;
    }, options?: Options): Promise<Sent>;
    /** List the status updates of the last 24 hours, your own and those of contacts, newest first. */
    list(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** Only the updates of this person. */
      contact?: string | null;
    }, options?: Options): Promise<Array<Message>>;
    /** Post an image as a status update. */
    postImage(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & StatusFile, options?: Options): Promise<Message>;
    /** Post a text as a status update. */
    postText(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & StatusText, options?: Options): Promise<Message>;
    /** Post a video as a status update. */
    postVideo(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & StatusFile, options?: Options): Promise<Message>;
    /** Post a voice note as a status update. Any audio file is converted. */
    postVoice(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & StatusVoice, options?: Options): Promise<Message>;
    /** Show a status that is out already to more people, for the rest of its 24 hours. */
    sendMore(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the message, from the answer to sending it or from an event. */
      id: string;
    } & {
      /** The people who should see the status too, by phone number. */
      audience: Array<string>;
    }, options?: Options): Promise<Message>;
  };
  templates: {
    /** Delete a template. */
    delete(input: {
      /** The id of the template. You choose it when you save one. */
      id: string;
    }, options?: Options): Promise<Done>;
    /** Read one template. */
    get(input: {
      /** The id of the template. You choose it when you save one. */
      id: string;
    }, options?: Options): Promise<Template>;
    /** List the templates. */
    list(input?: Record<string, never>, options?: Options): Promise<Array<Template>>;
    /** Keep a message with places to fill in, such as `Hi {{name}}`. */
    save(input: {
      /** Your own name for it, such as `welcome`. */
      id: string;
    } & {
      /** Any kind of message. Its texts may hold places such as `{{name}}`. */
      content: {
        /** Show a preview of the first link in the text. */
        link_preview?: boolean;
        text: string;
        type: "text";
      } | {
        description?: string | null;
        /** A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself. */
        picture?: {
          base64?: string | null;
          id?: string | null;
          /** Found from the file itself when left out. */
          mime?: string | null;
          /** The file name people see. */
          name?: string | null;
          url?: string | null;
        } | null;
        /** Text above the link. */
        text?: string | null;
        title?: string | null;
        type: "link";
        url: string;
      } | {
        caption?: string | null;
        /** Shrink it to 1600 pixels first, like the phone app does. */
        compress?: boolean;
        /** A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself. */
        file: {
          base64?: string | null;
          id?: string | null;
          /** Found from the file itself when left out. */
          mime?: string | null;
          /** The file name people see. */
          name?: string | null;
          url?: string | null;
        };
        type: "image";
        view_once?: boolean;
      } | {
        caption?: string | null;
        /** Shrink it to 1280 pixels first, like the phone app does. */
        compress?: boolean;
        /** A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself. */
        file: {
          base64?: string | null;
          id?: string | null;
          /** Found from the file itself when left out. */
          mime?: string | null;
          /** The file name people see. */
          name?: string | null;
          url?: string | null;
        };
        type: "video";
        view_once?: boolean;
      } | {
        caption?: string | null;
        /** A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself. */
        file: {
          base64?: string | null;
          id?: string | null;
          /** Found from the file itself when left out. */
          mime?: string | null;
          /** The file name people see. */
          name?: string | null;
          url?: string | null;
        };
        type: "gif";
      } | {
        /** A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself. */
        file: {
          base64?: string | null;
          id?: string | null;
          /** Found from the file itself when left out. */
          mime?: string | null;
          /** The file name people see. */
          name?: string | null;
          url?: string | null;
        };
        type: "video_note";
      } | {
        /** A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself. */
        file: {
          base64?: string | null;
          id?: string | null;
          /** Found from the file itself when left out. */
          mime?: string | null;
          /** The file name people see. */
          name?: string | null;
          url?: string | null;
        };
        type: "voice";
        view_once?: boolean;
      } | {
        /** A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself. */
        file: {
          base64?: string | null;
          id?: string | null;
          /** Found from the file itself when left out. */
          mime?: string | null;
          /** The file name people see. */
          name?: string | null;
          url?: string | null;
        };
        type: "audio";
      } | {
        caption?: string | null;
        /** A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself. */
        file: {
          base64?: string | null;
          id?: string | null;
          /** Found from the file itself when left out. */
          mime?: string | null;
          /** The file name people see. */
          name?: string | null;
          url?: string | null;
        };
        type: "document";
      } | {
        /** A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself. */
        file: {
          base64?: string | null;
          id?: string | null;
          /** Found from the file itself when left out. */
          mime?: string | null;
          /** The file name people see. */
          name?: string | null;
          url?: string | null;
        };
        type: "sticker";
      } | {
        address?: string | null;
        latitude: number;
        longitude: number;
        name?: string | null;
        /** Shown on the message in place of the map. */
        picture?: {
          base64?: string | null;
          id?: string | null;
          /** Found from the file itself when left out. */
          mime?: string | null;
          /** The file name people see. */
          name?: string | null;
          url?: string | null;
        } | null;
        type: "location";
        url?: string | null;
      } | {
        accuracy_meters?: number | null;
        caption?: string | null;
        /** Direction in degrees from north. */
        heading?: number | null;
        latitude: number;
        longitude: number;
        /** Shown on the message in place of the map. */
        picture?: {
          base64?: string | null;
          id?: string | null;
          /** Found from the file itself when left out. */
          mime?: string | null;
          /** The file name people see. */
          name?: string | null;
          url?: string | null;
        } | null;
        /** Counts up with every update of the same live location. */
        sequence?: number;
        /** Meters per second. */
        speed?: number | null;
        type: "live_location";
      } | {
        contacts: Array<{
          email?: string | null;
          name: string;
          organization?: string | null;
          /** Phone number with country code. The person can then be opened in WhatsApp with one tap. */
          phone?: string | null;
          url?: string | null;
          /** A complete vCard. It replaces the other fields. */
          vcard?: string | null;
        }>;
        type: "contacts";
      } | {
        /** How many answers one person may pick. One when left out. */
        choices?: number;
        /** When the voting ends, in seconds since 1970. A vote after it does not count. */
        ends_at?: number | null;
        /** The people in the chat do not see who voted for what. You still do. */
        hidden_voters?: boolean;
        /** 2 to 12 answers. */
        options: Array<string>;
        question: string;
        type: "poll";
      } | {
        /** The right answer, written exactly like in `options`. */
        correct: string;
        options: Array<string>;
        question: string;
        type: "quiz";
      } | {
        /** Set when it was called off, which `messages.call_off` does. */
        canceled?: boolean;
        description?: string | null;
        ends_at?: number | null;
        /** Let people bring guests. */
        extra_guests?: boolean;
        join_link?: string | null;
        name: string;
        place?: {
          address?: string | null;
          latitude: number;
          longitude: number;
          name?: string | null;
        } | null;
        /** Unix time in seconds. */
        starts_at: number;
        type: "event";
      } | {
        /** The text on the button that opens the list. */
        button: string;
        footer?: string | null;
        sections: Array<{
          rows: Array<{
            description?: string | null;
            /** Comes back in the webhook when someone picks this row. */
            id: string;
            title: string;
          }>;
          title?: string;
        }>;
        text: string;
        title?: string | null;
        type: "list";
      } | {
        buttons: Array<{
          id: string;
          text: string;
          type: "reply";
        } | {
          text: string;
          type: "url";
          url: string;
        } | {
          phone: string;
          text: string;
          type: "call";
        } | {
          code: string;
          text: string;
          type: "copy";
        } | {
          key: string;
          /** What a Pix key is. */
          key_type: "cpf" | "cnpj" | "email" | "phone" | "random";
          /** Who gets the money, as people see it. */
          name: string;
          type: "pix";
        } | {
          name: string;
          params: unknown;
          type: "other";
        }>;
        /** A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself. */
        file?: {
          base64?: string | null;
          id?: string | null;
          /** Found from the file itself when left out. */
          mime?: string | null;
          /** The file name people see. */
          name?: string | null;
          url?: string | null;
        } | null;
        footer?: string | null;
        text: string;
        title?: string | null;
        type: "buttons";
      } | {
        /** 2 to 10 cards. */
        cards: Array<{
          buttons: Array<{
            id: string;
            text: string;
            type: "reply";
          } | {
            text: string;
            type: "url";
            url: string;
          } | {
            phone: string;
            text: string;
            type: "call";
          } | {
            code: string;
            text: string;
            type: "copy";
          } | {
            key: string;
            /** What a Pix key is. */
            key_type: "cpf" | "cnpj" | "email" | "phone" | "random";
            /** Who gets the money, as people see it. */
            name: string;
            type: "pix";
          } | {
            name: string;
            params: unknown;
            type: "other";
          }>;
          /** An image or a video. */
          file: {
            base64?: string | null;
            id?: string | null;
            /** Found from the file itself when left out. */
            mime?: string | null;
            /** The file name people see. */
            name?: string | null;
            url?: string | null;
          };
          footer?: string | null;
          text: string;
          title?: string;
        }>;
        footer?: string | null;
        text: string;
        type: "carousel";
      } | {
        /** Three letters, such as `USD`. */
        currency?: string | null;
        description?: string | null;
        /** A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself. */
        file?: {
          base64?: string | null;
          id?: string | null;
          /** Found from the file itself when left out. */
          mime?: string | null;
          /** The file name people see. */
          name?: string | null;
          url?: string | null;
        } | null;
        footer?: string | null;
        /** The business that owns the catalog. */
        owner: string;
        price?: number | null;
        product_id: string;
        /** Lower than the price, which is then shown crossed out. */
        sale_price?: number | null;
        text?: string | null;
        title: string;
        type: "product";
        url?: string | null;
      } | {
        /** The text on the button that opens the list. */
        button: string;
        footer?: string | null;
        /** The business that owns the catalog. */
        owner: string;
        /** At most 30 products in all. The picture of the first one is on the message. */
        sections: Array<{
          /** The ids of the products, from `business.products`. */
          products: Array<string>;
          title?: string;
        }>;
        text: string;
        title?: string | null;
        type: "products";
      } | {
        description?: string | null;
        /** A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself. */
        file?: {
          base64?: string | null;
          id?: string | null;
          /** Found from the file itself when left out. */
          mime?: string | null;
          /** The file name people see. */
          name?: string | null;
          url?: string | null;
        } | null;
        footer?: string | null;
        /** The business that owns the catalog. */
        owner: string;
        text?: string | null;
        title: string;
        type: "catalog";
      } | {
        currency?: string | null;
        /** How many products. */
        items?: number | null;
        /** The id of the order. */
        order: string;
        /** The business that sells them. */
        seller?: string | null;
        text?: string | null;
        title?: string | null;
        /** Opens the order. WhatsApp makes it together with the id. */
        token: string;
        /** The total times 1000. */
        total_1000?: number | null;
        type: "order";
      } | {
        bill: {
          /** Three letters, such as `BRL`. */
          currency: string;
          /** Nothing has to be delivered. */
          digital?: boolean;
          discount?: number | null;
          items: Array<{
            /** Your own code of the product. */
            code?: string | null;
            name: string;
            /** For one piece. */
            price: number;
            quantity?: number;
            /** Lower than the price, which is then shown crossed out. */
            sale_price?: number | null;
          }>;
          /** The ways to pay. Without one the bill only shows what was ordered. */
          pay?: Array<{
            key: string;
            /** What a Pix key is. */
            key_type: "cpf" | "cnpj" | "email" | "phone" | "random";
            /** Who gets the money, as people see it. */
            name: string;
            type: "pix";
          } | {
            code: string;
            key: string;
            /** What a Pix key is. */
            key_type: "cpf" | "cnpj" | "email" | "phone" | "random";
            name: string;
            type: "pix_code";
          } | {
            type: "link";
            url: string;
          } | {
            number: string;
            type: "boleto";
          } | {
            settings: unknown;
            type: "other";
          }>;
          /** Your own number of the order. `messages.send_order_status` names it again. */
          reference: string;
          shipping?: number | null;
          tax?: number | null;
        };
        /** An image above it. */
        file?: {
          base64?: string | null;
          id?: string | null;
          /** Found from the file itself when left out. */
          mime?: string | null;
          /** The file name people see. */
          name?: string | null;
          url?: string | null;
        } | null;
        footer?: string | null;
        text: string;
        type: "bill";
      } | {
        footer?: string | null;
        /** Why, such as the reason it was cancelled. */
        note?: string | null;
        /** The `reference` of the bill. */
        reference: string;
        /** How far an order is. */
        status: "pending" | "processing" | "partially_shipped" | "shipped" | "completed" | "canceled";
        text: string;
        type: "order_status";
      } | {
        /** A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself. */
        file: {
          base64?: string | null;
          id?: string | null;
          /** Found from the file itself when left out. */
          mime?: string | null;
          /** The file name people see. */
          name?: string | null;
          url?: string | null;
        };
        note?: string | null;
        /** Your own number of the invoice. */
        token?: string | null;
        type: "invoice";
      } | {
        amount: number;
        /** Three letters, such as `INR`. */
        currency: string;
        /** Unix time in seconds. */
        expires_at?: number | null;
        note?: string | null;
        type: "payment_request";
      } | {
        /** Set when it was called off, which `messages.call_off` does. */
        canceled?: boolean;
        /** Unix time in seconds. */
        starts_at: number;
        title: string;
        type: "scheduled_call";
        video?: boolean;
      } | {
        caption?: string | null;
        /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
        channel: string;
        name: string;
        /** The picture on the card. */
        picture?: {
          base64?: string | null;
          id?: string | null;
          /** Found from the file itself when left out. */
          mime?: string | null;
          /** The file name people see. */
          name?: string | null;
          url?: string | null;
        } | null;
        type: "channel_invite";
      } | {
        /** Such as `{"extendedTextMessage": {"text": "Hello"}}`. Bytes are base64. It goes out as it is, without mentions or an answer added. */
        message: unknown;
        type: "raw";
      } | {
        caption?: string | null;
        /** The code at the end of the invite link, or the one a group operation returned for this person. */
        code: string;
        expires_at?: number | null;
        /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
        group: string;
        name: string;
        type: "group_invite";
      } | {
        caption?: string | null;
        /** A phone number with country code, or a WhatsApp address such as `120363025@g.us`. */
        channel: string;
        expires_at?: number | null;
        name: string;
        type: "channel_admin_invite";
      } | {
        /** 2 to 30 images or videos. */
        items: Array<{
          caption?: string | null;
          /** An image or a video. */
          file: {
            base64?: string | null;
            id?: string | null;
            /** Found from the file itself when left out. */
            mime?: string | null;
            /** The file name people see. */
            name?: string | null;
            url?: string | null;
          };
        }>;
        type: "album";
      } | {
        type: "phone_request";
      } | {
        footer?: string | null;
        text: string;
        type: "location_request";
      } | {
        /** What fills the blanks, in Meta's own form: `[{"type": "body", "parameters": [{"type": "text", "text": "Ben"}]}]`. */
        components?: Array<unknown>;
        /** The language of the template as Meta writes it, such as `id` or `en_US`. */
        language: string;
        name: string;
        type: "template";
      } | {
        /** The text on the button that opens the form. */
        button: string;
        /** What the first screen gets to show. */
        data?: unknown;
        /** Send a flow that is not published yet, to try it. */
        draft?: boolean;
        /** The id of the flow, or its name. */
        flow: string;
        footer?: string | null;
        /** The first screen. Without it, the endpoint of the flow is asked. */
        screen?: string | null;
        text: string;
        title?: string | null;
        /** Your own word for this one form. It comes back with the answers. */
        token?: string | null;
        type: "flow";
      } | {
        kind: string;
        text?: string | null;
        type: "other";
      } | {
        reason: string;
        type: "unreadable";
      } | {
        description?: string | null;
        /** Where it was picked: `list`, `buttons`, `template` or `interactive`. */
        from?: string;
        id: string;
        text: string;
        type: "choice";
      };
    }, options?: Options): Promise<Template>;
    /** Send a template with its places filled in. */
    send(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
      /** The id of the template. */
      template: string;
    } & {
      /** Your own data about the message. */
      metadata?: unknown;
      /** Unix time in seconds. Sent now when left out. */
      send_at?: number | null;
      /** Who gets a message: a phone number with country code, a username such as `@demo`, or the address of a group or channel. */
      to: string;
      /** What stands in its open places, each by its name. */
      variables?: Record<string, string>;
    }, options?: Options): Promise<Message>;
  };
  webhooks: {
    /** Send events to an address of yours, of one device or of all. */
    create(input?: {
      /** Accept a certificate that cannot be verified. Only for a receiver on your own network. */
      accept_invalid_certificate?: boolean;
      /** Only events of these chats. Empty means every chat. */
      chats?: Array<Address>;
      /** Wait this many seconds after a message for more of the same chat, and give them in one event. Its `payload` is the first message, and `payload.messages` holds all of them. After a minute the event goes out in any case. */
      collect_seconds?: number;
      /** The device to listen to. Every device when left out. */
      device?: string;
      /** Put the file of a message into its event as base64 when it is at most this many megabytes. Zero puts in none. */
      embed_files_mb?: number;
      /** Put the message as WhatsApp sent it into its event as `payload.raw`, in the same JSON that `messages.raw` gives, where bytes are base64. Missing when `messages.raw` has nothing for it either. */
      embed_raw?: boolean;
      /** Put the name of the event behind the address, such as `/messages-upsert`. Only with the form of Evolution API. */
      event_in_address?: boolean;
      /** Event names, or `message.*` for a group of them. Empty means every event but `message.sent`, so that a bot that answers everything never answers itself. */
      events?: Array<string>;
      /** Whose form the events have. With `evolution_api` a receiver that was written for Evolution API goes on without a change, and `events` takes its names, such as `MESSAGES_UPSERT`. With `waha` the same goes for WAHA and names such as `message.any`, with `openwa` for OpenWA and names such as `message.received`, and with `wuzapi` or `wuzapi_json` for WuzAPI and names such as `ReadReceipt`. With `google_sheets` every message that came or went is a row in your Google Sheet: `url` is the address of the script in it and `secret` the key in that script. */
      form?: Form;
      /** Extra headers for the receiver, such as an authorization. */
      headers?: Record<string, string>;
      /** Only messages of these kinds, such as `text` or `image`. Empty means every kind. Other events are not affected. */
      kinds?: Array<string>;
      /** Take one event and no more, for a program that asks something and waits for the answer. The webhook is gone when that event was delivered or given up. */
      once?: boolean;
      /** Pause this webhook by itself when this many events in a row could not be delivered. Zero never does. What comes meanwhile waits for up to a week, and one event is tried again at least every five minutes. When it is taken, all go on in their order. Saving the webhook, for example with `paused: false`, lets them go on at once. */
      pause_after_failures?: number;
      /** The webhook stays and gets nothing. */
      paused?: boolean;
      /** How many times an event is sent again when the receiver does not take it. Zero means one try and no more. Left out, it is ten times within about a day. */
      retries?: number | null;
      /** Wait equally long before every new try: `retry_wait_seconds`, or five seconds without it. */
      retry_same_wait?: boolean;
      /** Seconds before the second try. Each later wait is twice as long as the one before, up to eight hours. Left out, the waits go from five seconds to eight hours. */
      retry_wait_seconds?: number | null;
      /** Signs every request. The server's own secret is used when you leave it out. */
      secret?: string | null;
      /** Nothing from channels. */
      skip_channels?: boolean;
      /** Leave out chats with one person. */
      skip_direct?: boolean;
      /** Nothing from groups. */
      skip_groups?: boolean;
      /** Leave out what this number sent itself. */
      skip_own?: boolean;
      /** No statuses of contacts. */
      skip_statuses?: boolean;
      /** Gone after this moment, in Unix seconds. */
      until?: number | null;
      /** Where to send the events. Several addresses are separated by commas. A queue server can stand here too: `amqp://user:password@host/vhost?queue=name` for RabbitMQ, `nats://host/subject`, `kafka://host/topic`, `sqs://key:secret@sqs.region.amazonaws.com/account/queue` or `pusher://key:secret@host/app`. Its password is shown as `***`, and stays as it is when you save it that way. */
      url?: string;
    }, options?: Options): Promise<Webhook>;
    /** Remove a webhook. */
    delete(input: {
      /** The id of the webhook, from `webhooks.list`. */
      id: string;
    }, options?: Options): Promise<Done>;
    /** List what was sent to a webhook and how the receiver answered, newest first. */
    deliveries(input: {
      /** The id of the webhook, from `webhooks.list`. */
      id: string;
      /** Continue before the `id` of the last one you have. */
      before?: number | null;
      /** Only the delivery with this `id`, and with it its tries. */
      delivery?: number | null;
      /** 1 to 200, 50 when left out. */
      limit?: number | null;
      /** `delivered`, `waiting` or `failed`. */
      state?: string | null;
    }, options?: Options): Promise<Array<Delivery>>;
    /** Read one webhook. */
    get(input: {
      /** The id of the webhook, from `webhooks.list`. */
      id: string;
    }, options?: Options): Promise<Webhook>;
    /** List the webhooks. */
    list(input?: {
      /** Only the webhooks of this device. */
      device?: string | null;
    }, options?: Options): Promise<Array<Webhook>>;
    /** Send one delivery again. */
    resend(input: {
      /** The id of the webhook that should get the events again. */
      id: number;
    }, options?: Options): Promise<Resent>;
    /** Send everything again that a webhook did not accept yet, or everything that happened since a moment. */
    resendFailed(input: {
      /** The id of the webhook, from `webhooks.list`. */
      id: string;
    } & {
      /** Only these events, such as `message`. */
      events?: Array<string>;
      /** Unix seconds. Everything since then goes out once more, also what was accepted. Without it, only what failed. */
      since?: number | null;
      /** Unix seconds. Now, when it is left out. */
      until?: number | null;
    }, options?: Options): Promise<Resent>;
    /** Make the script for a Google Sheet, with a new key in it. The key is the secret of its webhook. */
    sheetScript(input?: Record<string, never>, options?: Options): Promise<SheetScript>;
    /** Send a sample event now and read what the receiver answered. */
    test(input: {
      /** The id of the webhook, from `webhooks.list`. */
      id: string;
    }, options?: Options): Promise<Tested>;
    /** Change a webhook. Only the fields you send change. A new url clears the secret and headers unless you send them too. */
    update(input: {
      id: string;
    } & {
      /** Accept a certificate that cannot be verified. Only for a receiver on your own network. */
      accept_invalid_certificate?: boolean;
      /** Only events of these chats. Empty means every chat. */
      chats?: Array<string>;
      /** Wait this many seconds after a message for more of the same chat, and give them in one event. Its `payload` is the first message, and `payload.messages` holds all of them. After a minute the event goes out in any case. */
      collect_seconds?: number;
      /** Put the file of a message into its event as base64 when it is at most this many megabytes. Zero puts in none. */
      embed_files_mb?: number;
      /** Put the message as WhatsApp sent it into its event as `payload.raw`, in the same JSON that `messages.raw` gives, where bytes are base64. Missing when `messages.raw` has nothing for it either. */
      embed_raw?: boolean;
      /** Put the name of the event behind the address, such as `/messages-upsert`. Only with the form of Evolution API. */
      event_in_address?: boolean;
      /** Event names, or `message.*` for a group of them. Empty means every event but `message.sent`, so that a bot that answers everything never answers itself. */
      events?: Array<string>;
      /** Whose form the events have. With `evolution_api` a receiver that was written for Evolution API goes on without a change, and `events` takes its names, such as `MESSAGES_UPSERT`. With `waha` the same goes for WAHA and names such as `message.any`, with `openwa` for OpenWA and names such as `message.received`, and with `wuzapi` or `wuzapi_json` for WuzAPI and names such as `ReadReceipt`. With `google_sheets` every message that came or went is a row in your Google Sheet: `url` is the address of the script in it and `secret` the key in that script. */
      form?: "wavepost" | "evolution_api" | "waha" | "openwa" | "wuzapi" | "wuzapi_json" | "google_sheets";
      /** Extra headers for the receiver, such as an authorization. */
      headers?: Record<string, string>;
      /** Only messages of these kinds, such as `text` or `image`. Empty means every kind. Other events are not affected. */
      kinds?: Array<string>;
      /** Take one event and no more, for a program that asks something and waits for the answer. The webhook is gone when that event was delivered or given up. */
      once?: boolean;
      /** Pause this webhook by itself when this many events in a row could not be delivered. Zero never does. What comes meanwhile waits for up to a week, and one event is tried again at least every five minutes. When it is taken, all go on in their order. Saving the webhook, for example with `paused: false`, lets them go on at once. */
      pause_after_failures?: number;
      /** The webhook stays and gets nothing. */
      paused?: boolean;
      /** How many times an event is sent again when the receiver does not take it. Zero means one try and no more. Left out, it is ten times within about a day. */
      retries?: number | null;
      /** Wait equally long before every new try: `retry_wait_seconds`, or five seconds without it. */
      retry_same_wait?: boolean;
      /** Seconds before the second try. Each later wait is twice as long as the one before, up to eight hours. Left out, the waits go from five seconds to eight hours. */
      retry_wait_seconds?: number | null;
      /** Signs every request. The server's own secret is used when you leave it out. */
      secret?: string | null;
      /** Nothing from channels. */
      skip_channels?: boolean;
      /** Leave out chats with one person. */
      skip_direct?: boolean;
      /** Nothing from groups. */
      skip_groups?: boolean;
      /** Leave out what this number sent itself. */
      skip_own?: boolean;
      /** No statuses of contacts. */
      skip_statuses?: boolean;
      /** Gone after this moment, in Unix seconds. */
      until?: number | null;
      /** Where to send the events. Several addresses are separated by commas. A queue server can stand here too: `amqp://user:password@host/vhost?queue=name` for RabbitMQ, `nats://host/subject`, `kafka://host/topic`, `sqs://key:secret@sqs.region.amazonaws.com/account/queue` or `pusher://key:secret@host/app`. Its password is shown as `***`, and stays as it is when you save it that way. */
      url?: string;
    }, options?: Options): Promise<Webhook>;
  };
  whatsapp: {
    /** List the AI bots that WhatsApp itself offers. */
    bots(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    }, options?: Options): Promise<Array<WhatsAppBot>>;
    /** Send a piece of WhatsApp's own protocol. For an `iq` the answer comes back. */
    node(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & WhatsAppNode, options?: Options): Promise<NodeAnswer>;
    /** Ask WhatsApp a question by the number of its document, or change something with it. */
    query(input: {
      /** The id of a device, or `default` for the only one there is. */
      device: string;
    } & WhatsAppQuery, options?: Options): Promise<unknown>;
  };
}

export const operations: Record<string, Record<string, [verb: string, path: string, file?: true]>> = {
  blasts: {
    cancel: ['POST', '/v1/devices/{device}/blasts/{id}/cancel'],
    create: ['POST', '/v1/devices/{device}/blasts'],
    get: ['GET', '/v1/devices/{device}/blasts/{id}'],
    list: ['GET', '/v1/devices/{device}/blasts'],
    pause: ['POST', '/v1/devices/{device}/blasts/{id}/pause'],
    preview: ['POST', '/v1/devices/{device}/blasts/preview'],
    recipients: ['GET', '/v1/devices/{device}/blasts/{id}/recipients'],
    resume: ['POST', '/v1/devices/{device}/blasts/{id}/resume'],
    retry: ['POST', '/v1/devices/{device}/blasts/{id}/retry'],
  },
  bots: {
    conversation: ['GET', '/v1/devices/{device}/bot-conversations/{chat}'],
    conversations: ['GET', '/v1/devices/{device}/bot-conversations'],
    create: ['POST', '/v1/devices/{device}/bots'],
    delete: ['DELETE', '/v1/devices/{device}/bots/{id}'],
    end: ['DELETE', '/v1/devices/{device}/bot-conversations/{chat}'],
    get: ['GET', '/v1/devices/{device}/bots/{id}'],
    list: ['GET', '/v1/devices/{device}/bots'],
    models: ['POST', '/v1/devices/{device}/bots/models'],
    pause: ['POST', '/v1/devices/{device}/bot-conversations/{chat}/pause'],
    resume: ['POST', '/v1/devices/{device}/bot-conversations/{chat}/resume'],
    start: ['POST', '/v1/devices/{device}/bots/{id}/start'],
    test: ['POST', '/v1/devices/{device}/bots/{id}/test'],
    update: ['PATCH', '/v1/devices/{device}/bots/{id}'],
  },
  business: {
    addCollection: ['POST', '/v1/devices/{device}/business/collections'],
    addProduct: ['POST', '/v1/devices/{device}/business/products'],
    change: ['PATCH', '/v1/devices/{device}/business'],
    changeCollection: ['PATCH', '/v1/devices/{device}/business/collections/{collection}'],
    changeProduct: ['PATCH', '/v1/devices/{device}/business/products/{product}'],
    collections: ['GET', '/v1/devices/{device}/business/{business}/collections'],
    deleteCollection: ['DELETE', '/v1/devices/{device}/business/collections/{collection}'],
    deleteProduct: ['DELETE', '/v1/devices/{device}/business/products/{product}'],
    get: ['GET', '/v1/devices/{device}/business/{business}'],
    order: ['GET', '/v1/devices/{device}/business/{business}/orders/{order}'],
    products: ['GET', '/v1/devices/{device}/business/{business}/products'],
    removeCover: ['DELETE', '/v1/devices/{device}/business/cover/{photo}'],
  },
  calls: {
    answer: ['POST', '/v1/devices/{device}/calls/{call}/answer'],
    current: ['GET', '/v1/devices/{device}/calls/current'],
    deleteRecording: ['DELETE', '/v1/devices/{device}/calls/{call}/recording'],
    get: ['GET', '/v1/devices/{device}/calls/{call}'],
    hangUp: ['POST', '/v1/devices/{device}/calls/{call}/hangup'],
    link: ['POST', '/v1/devices/{device}/calls/link'],
    list: ['GET', '/v1/devices/{device}/calls'],
    mute: ['PUT', '/v1/devices/{device}/calls/{call}/mute'],
    play: ['POST', '/v1/devices/{device}/calls/{call}/play'],
    record: ['POST', '/v1/devices/{device}/calls/{call}/record'],
    recording: ['GET', '/v1/devices/{device}/calls/{call}/recording', true],
    reject: ['POST', '/v1/devices/{device}/calls/{call}/reject'],
    start: ['POST', '/v1/devices/{device}/calls'],
    stopPlaying: ['DELETE', '/v1/devices/{device}/calls/{call}/play'],
    stopRecording: ['POST', '/v1/devices/{device}/calls/{call}/record/stop'],
    words: ['POST', '/v1/devices/{device}/calls/{call}/words'],
  },
  channels: {
    admins: ['GET', '/v1/devices/{device}/channels/{channel}/admins'],
    becomeAdmin: ['POST', '/v1/devices/{device}/channels/{channel}/admins/accept'],
    countries: ['GET', '/v1/channels/countries'],
    counts: ['GET', '/v1/devices/{device}/channels/{channel}/counts'],
    create: ['POST', '/v1/devices/{device}/channels'],
    delete: ['DELETE', '/v1/devices/{device}/channels/{channel}'],
    demote: ['POST', '/v1/devices/{device}/channels/{channel}/admins/demote'],
    directory: ['GET', '/v1/devices/{device}/channels/directory'],
    file: ['GET', '/v1/devices/{device}/channels/{channel}/messages/{server_id}/file', true],
    follow: ['POST', '/v1/devices/{device}/channels/{channel}/follow'],
    followers: ['GET', '/v1/devices/{device}/channels/{channel}/followers'],
    get: ['GET', '/v1/devices/{device}/channels/{channel}'],
    inviteAdmin: ['POST', '/v1/devices/{device}/channels/{channel}/admins/invites'],
    list: ['GET', '/v1/devices/{device}/channels'],
    live: ['POST', '/v1/devices/{device}/channels/{channel}/live'],
    liveList: ['GET', '/v1/devices/{device}/live-channels'],
    liveStop: ['DELETE', '/v1/devices/{device}/channels/{channel}/live'],
    messages: ['GET', '/v1/devices/{device}/channels/{channel}/messages'],
    mute: ['POST', '/v1/devices/{device}/channels/{channel}/mute'],
    preview: ['GET', '/v1/devices/{device}/channels/preview'],
    react: ['POST', '/v1/devices/{device}/channels/{channel}/messages/{server_id}/reaction'],
    removePicture: ['DELETE', '/v1/devices/{device}/channels/{channel}/picture'],
    seen: ['POST', '/v1/devices/{device}/channels/{channel}/seen'],
    setPicture: ['PUT', '/v1/devices/{device}/channels/{channel}/picture'],
    transfer: ['POST', '/v1/devices/{device}/channels/{channel}/owner'],
    unfollow: ['DELETE', '/v1/devices/{device}/channels/{channel}/follow'],
    uninviteAdmin: ['DELETE', '/v1/devices/{device}/channels/{channel}/admins/invites/{user}'],
    unmute: ['DELETE', '/v1/devices/{device}/channels/{channel}/mute'],
    update: ['PATCH', '/v1/devices/{device}/channels/{channel}'],
  },
  chats: {
    archive: ['POST', '/v1/devices/{device}/chats/{chat}/archive'],
    changeAll: ['POST', '/v1/devices/{device}/chats/all'],
    clear: ['POST', '/v1/devices/{device}/chats/{chat}/clear'],
    delete: ['DELETE', '/v1/devices/{device}/chats/{chat}'],
    disappearing: ['PUT', '/v1/devices/{device}/chats/{chat}/disappearing'],
    get: ['GET', '/v1/devices/{device}/chats/{chat}'],
    list: ['GET', '/v1/devices/{device}/chats'],
    loadHistory: ['POST', '/v1/devices/{device}/chats/{chat}/history'],
    lock: ['POST', '/v1/devices/{device}/chats/{chat}/lock'],
    mute: ['POST', '/v1/devices/{device}/chats/{chat}/mute'],
    pin: ['POST', '/v1/devices/{device}/chats/{chat}/pin'],
    read: ['DELETE', '/v1/devices/{device}/chats/{chat}/unread'],
    typing: ['POST', '/v1/devices/{device}/chats/{chat}/typing'],
    unarchive: ['DELETE', '/v1/devices/{device}/chats/{chat}/archive'],
    unlock: ['DELETE', '/v1/devices/{device}/chats/{chat}/lock'],
    unmute: ['DELETE', '/v1/devices/{device}/chats/{chat}/mute'],
    unpin: ['DELETE', '/v1/devices/{device}/chats/{chat}/pin'],
    unread: ['POST', '/v1/devices/{device}/chats/{chat}/unread'],
  },
  chatwoot: {
    bringHistory: ['POST', '/v1/devices/{device}/chatwoot/history'],
    connect: ['PATCH', '/v1/devices/{device}/chatwoot'],
    disconnect: ['DELETE', '/v1/devices/{device}/chatwoot'],
    get: ['GET', '/v1/devices/{device}/chatwoot'],
    history: ['GET', '/v1/devices/{device}/chatwoot/history'],
    list: ['GET', '/v1/chatwoot'],
  },
  cloud: {
    analytics: ['GET', '/v1/devices/{device}/cloud/analytics'],
    changeFlow: ['PATCH', '/v1/devices/{device}/cloud/flows/{flow}'],
    changeQrCode: ['PATCH', '/v1/devices/{device}/cloud/qr-codes/{code}'],
    changeShop: ['PATCH', '/v1/devices/{device}/cloud/shop'],
    changeTemplate: ['PATCH', '/v1/devices/{device}/cloud/templates/{template}'],
    connect: ['PUT', '/v1/devices/{device}/cloud'],
    copyFlows: ['POST', '/v1/devices/{device}/cloud/flows/copy'],
    createFlow: ['POST', '/v1/devices/{device}/cloud/flows'],
    createQrCode: ['POST', '/v1/devices/{device}/cloud/qr-codes'],
    createTemplate: ['POST', '/v1/devices/{device}/cloud/templates'],
    deleteFlow: ['DELETE', '/v1/devices/{device}/cloud/flows/{flow}'],
    deleteMedia: ['DELETE', '/v1/devices/{device}/cloud/media/{media}'],
    deleteQrCode: ['DELETE', '/v1/devices/{device}/cloud/qr-codes/{code}'],
    deleteTemplate: ['DELETE', '/v1/devices/{device}/cloud/templates'],
    deregister: ['POST', '/v1/devices/{device}/cloud/deregister'],
    disconnect: ['DELETE', '/v1/devices/{device}/cloud'],
    flow: ['GET', '/v1/devices/{device}/cloud/flows/{flow}'],
    flowEndpoint: ['GET', '/v1/devices/{device}/cloud/flow-endpoint'],
    flowJson: ['GET', '/v1/devices/{device}/cloud/flows/{flow}/json'],
    flowMetrics: ['GET', '/v1/devices/{device}/cloud/flows/{flow}/metrics'],
    flows: ['GET', '/v1/devices/{device}/cloud/flows'],
    get: ['GET', '/v1/devices/{device}/cloud'],
    graph: ['POST', '/v1/devices/{device}/cloud/graph'],
    media: ['GET', '/v1/devices/{device}/cloud/media/{media}'],
    mediaFile: ['GET', '/v1/devices/{device}/cloud/media/{media}/file', true],
    numbers: ['GET', '/v1/devices/{device}/cloud/numbers'],
    publishFlow: ['POST', '/v1/devices/{device}/cloud/flows/{flow}/publish'],
    qrCode: ['GET', '/v1/devices/{device}/cloud/qr-codes/{code}'],
    qrCodes: ['GET', '/v1/devices/{device}/cloud/qr-codes'],
    register: ['POST', '/v1/devices/{device}/cloud/register'],
    requestCode: ['POST', '/v1/devices/{device}/cloud/request-code'],
    retireFlow: ['POST', '/v1/devices/{device}/cloud/flows/{flow}/retire'],
    setFlowEndpoint: ['PUT', '/v1/devices/{device}/cloud/flow-endpoint'],
    setFlowJson: ['PUT', '/v1/devices/{device}/cloud/flows/{flow}/json'],
    setPin: ['PUT', '/v1/devices/{device}/cloud/pin'],
    shop: ['GET', '/v1/devices/{device}/cloud/shop'],
    signUp: ['POST', '/v1/cloud/sign-up'],
    template: ['GET', '/v1/devices/{device}/cloud/templates/{template}'],
    templates: ['GET', '/v1/devices/{device}/cloud/templates'],
    token: ['GET', '/v1/devices/{device}/cloud/token'],
    uploadMedia: ['POST', '/v1/devices/{device}/cloud/media'],
    verifyCode: ['POST', '/v1/devices/{device}/cloud/verify-code'],
  },
  codes: {
    check: ['POST', '/v1/devices/{device}/codes/check'],
    send: ['POST', '/v1/devices/{device}/codes'],
  },
  communities: {
    add: ['POST', '/v1/devices/{device}/communities/{community}/participants'],
    close: ['DELETE', '/v1/devices/{device}/communities/{community}'],
    create: ['POST', '/v1/devices/{device}/communities'],
    demote: ['POST', '/v1/devices/{device}/communities/{community}/admins/demote'],
    groups: ['GET', '/v1/devices/{device}/communities/{community}/groups'],
    joinGroup: ['POST', '/v1/devices/{device}/communities/{community}/groups/{group}/join'],
    link: ['POST', '/v1/devices/{device}/communities/{community}/groups'],
    list: ['GET', '/v1/devices/{device}/communities'],
    participants: ['GET', '/v1/devices/{device}/communities/{community}/participants'],
    promote: ['POST', '/v1/devices/{device}/communities/{community}/admins'],
    remove: ['POST', '/v1/devices/{device}/communities/{community}/participants/remove'],
    unlink: ['POST', '/v1/devices/{device}/communities/{community}/groups/unlink'],
  },
  contacts: {
    block: ['POST', '/v1/devices/{device}/contacts/{contact}/block'],
    blocked: ['GET', '/v1/devices/{device}/blocks'],
    byUsername: ['GET', '/v1/devices/{device}/usernames/{username}'],
    check: ['POST', '/v1/devices/{device}/contacts/check'],
    erase: ['DELETE', '/v1/devices/{device}/contacts/{contact}/data'],
    export: ['GET', '/v1/devices/{device}/contacts/{contact}/data'],
    get: ['GET', '/v1/devices/{device}/contacts/{contact}'],
    info: ['GET', '/v1/devices/{device}/contacts/{contact}/info'],
    list: ['GET', '/v1/devices/{device}/contacts'],
    muteStatus: ['POST', '/v1/devices/{device}/contacts/{contact}/status-mute'],
    picture: ['GET', '/v1/devices/{device}/contacts/{contact}/picture'],
    presence: ['GET', '/v1/devices/{device}/contacts/{contact}/presence'],
    remove: ['DELETE', '/v1/devices/{device}/contacts/{contact}'],
    report: ['POST', '/v1/devices/{device}/contacts/{contact}/report'],
    save: ['PUT', '/v1/devices/{device}/contacts/{contact}'],
    setFields: ['PATCH', '/v1/devices/{device}/contacts/{contact}/fields'],
    setNote: ['PUT', '/v1/devices/{device}/contacts/{contact}/note'],
    unblock: ['DELETE', '/v1/devices/{device}/contacts/{contact}/block'],
    unmuteStatus: ['DELETE', '/v1/devices/{device}/contacts/{contact}/status-mute'],
    unwatch: ['DELETE', '/v1/devices/{device}/contacts/{contact}/watch'],
    watch: ['POST', '/v1/devices/{device}/contacts/{contact}/watch'],
  },
  devices: {
    answerPasskey: ['POST', '/v1/devices/{device}/passkey'],
    bucket: ['GET', '/v1/devices/{device}/bucket'],
    changeSettings: ['PATCH', '/v1/devices/{device}/settings'],
    checkProxy: ['POST', '/v1/devices/{device}/proxy/check'],
    confirmPasskey: ['POST', '/v1/devices/{device}/passkey/confirm'],
    create: ['POST', '/v1/devices'],
    delete: ['DELETE', '/v1/devices/{device}'],
    endLinkPage: ['DELETE', '/v1/devices/{device}/link-page'],
    export: ['POST', '/v1/devices/{device}/export', true],
    get: ['GET', '/v1/devices/{device}'],
    health: ['GET', '/v1/devices/{device}/health'],
    import: ['POST', '/v1/devices/import'],
    linkPage: ['GET', '/v1/devices/{device}/link-page'],
    list: ['GET', '/v1/devices'],
    log: ['GET', '/v1/devices/{device}/log'],
    logout: ['POST', '/v1/devices/{device}/logout'],
    makeLinkPage: ['POST', '/v1/devices/{device}/link-page'],
    newChatLimit: ['GET', '/v1/devices/{device}/new-chat-limit'],
    newChats: ['GET', '/v1/devices/{device}/new-chats'],
    pairCode: ['POST', '/v1/devices/{device}/pair-code'],
    passkey: ['GET', '/v1/devices/{device}/passkey'],
    proxy: ['GET', '/v1/devices/{device}/proxy'],
    purge: ['POST', '/v1/devices/purge'],
    qr: ['GET', '/v1/devices/{device}/qr'],
    reconnect: ['POST', '/v1/devices/{device}/reconnect'],
    removeBucket: ['DELETE', '/v1/devices/{device}/bucket'],
    resync: ['POST', '/v1/devices/{device}/resync'],
    setBucket: ['PUT', '/v1/devices/{device}/bucket'],
    setProxy: ['PUT', '/v1/devices/{device}/proxy'],
    setWebhook: ['PATCH', '/v1/devices/{device}/webhook'],
    settings: ['GET', '/v1/devices/{device}/settings'],
    start: ['POST', '/v1/devices/{device}/start'],
    startMany: ['POST', '/v1/devices/start'],
    stats: ['GET', '/v1/devices/{device}/stats'],
    stop: ['POST', '/v1/devices/{device}/stop'],
    stopMany: ['POST', '/v1/devices/stop'],
    tags: ['GET', '/v1/tags'],
    test: ['POST', '/v1/devices/{device}/test'],
    testBucket: ['POST', '/v1/devices/{device}/bucket/test'],
    webhook: ['GET', '/v1/devices/{device}/webhook'],
  },
  events: {
    list: ['GET', '/v1/events/log'],
  },
  followUps: {
    create: ['POST', '/v1/devices/{device}/follow-ups'],
    delete: ['DELETE', '/v1/devices/{device}/follow-ups/{id}'],
    get: ['GET', '/v1/devices/{device}/follow-ups/{id}'],
    list: ['GET', '/v1/devices/{device}/follow-ups'],
    people: ['GET', '/v1/devices/{device}/follow-ups/{id}/people'],
    start: ['POST', '/v1/devices/{device}/follow-ups/{id}/start'],
    stop: ['POST', '/v1/devices/{device}/follow-ups/{id}/stop'],
    update: ['PATCH', '/v1/devices/{device}/follow-ups/{id}'],
  },
  groups: {
    add: ['POST', '/v1/devices/{device}/groups/{group}/participants'],
    approve: ['POST', '/v1/devices/{device}/groups/{group}/requests/approve'],
    create: ['POST', '/v1/devices/{device}/groups'],
    demote: ['POST', '/v1/devices/{device}/groups/{group}/participants/demote'],
    describe: ['PUT', '/v1/devices/{device}/groups/{group}/description'],
    get: ['GET', '/v1/devices/{device}/groups/{group}'],
    invite: ['GET', '/v1/devices/{device}/groups/{group}/invite'],
    join: ['POST', '/v1/devices/{device}/groups/join'],
    joinPrivate: ['POST', '/v1/devices/{device}/groups/join-private'],
    leave: ['POST', '/v1/devices/{device}/groups/{group}/leave'],
    list: ['GET', '/v1/devices/{device}/groups'],
    memberLabel: ['PUT', '/v1/devices/{device}/groups/{group}/member-label'],
    membersFile: ['GET', '/v1/devices/{device}/groups/{group}/members.csv', true],
    picture: ['GET', '/v1/devices/{device}/groups/{group}/picture'],
    preview: ['GET', '/v1/devices/{device}/groups/preview'],
    promote: ['POST', '/v1/devices/{device}/groups/{group}/participants/promote'],
    reject: ['POST', '/v1/devices/{device}/groups/{group}/requests/reject'],
    remove: ['POST', '/v1/devices/{device}/groups/{group}/participants/remove'],
    removePicture: ['DELETE', '/v1/devices/{device}/groups/{group}/picture'],
    rename: ['PUT', '/v1/devices/{device}/groups/{group}/name'],
    report: ['POST', '/v1/devices/{device}/groups/{group}/reports'],
    reportToWhatsapp: ['POST', '/v1/devices/{device}/groups/{group}/report-to-whatsapp'],
    reports: ['GET', '/v1/devices/{device}/groups/{group}/reports'],
    requests: ['GET', '/v1/devices/{device}/groups/{group}/requests'],
    resetInvite: ['POST', '/v1/devices/{device}/groups/{group}/invite/reset'],
    setPicture: ['PUT', '/v1/devices/{device}/groups/{group}/picture'],
    settings: ['PATCH', '/v1/devices/{device}/groups/{group}/settings'],
    stats: ['GET', '/v1/devices/{device}/groups/{group}/stats'],
  },
  incoming: {
    create: ['POST', '/v1/devices/{device}/incoming'],
    delete: ['DELETE', '/v1/devices/{device}/incoming/{id}'],
    get: ['GET', '/v1/devices/{device}/incoming/{id}'],
    list: ['GET', '/v1/devices/{device}/incoming'],
    renew: ['POST', '/v1/devices/{device}/incoming/{id}/address'],
    test: ['POST', '/v1/devices/{device}/incoming/{id}/test'],
    update: ['PATCH', '/v1/devices/{device}/incoming/{id}'],
  },
  keys: {
    change: ['PATCH', '/v1/keys/{id}'],
    create: ['POST', '/v1/keys'],
    list: ['GET', '/v1/keys'],
    revoke: ['DELETE', '/v1/keys/{id}'],
  },
  labels: {
    add: ['POST', '/v1/devices/{device}/labels/{label}/chats/{chat}'],
    addMessage: ['POST', '/v1/devices/{device}/labels/{label}/messages/{id}'],
    delete: ['DELETE', '/v1/devices/{device}/labels/{label}'],
    list: ['GET', '/v1/devices/{device}/labels'],
    save: ['PUT', '/v1/devices/{device}/labels/{label}'],
    take: ['DELETE', '/v1/devices/{device}/labels/{label}/chats/{chat}'],
    takeMessage: ['DELETE', '/v1/devices/{device}/labels/{label}/messages/{id}'],
  },
  media: {
    convert: ['POST', '/v1/media/convert'],
    delete: ['DELETE', '/v1/media/{id}'],
    get: ['GET', '/v1/media/{id}', true],
    upload: ['POST', '/v1/media'],
  },
  messages: {
    answerEvent: ['PUT', '/v1/devices/{device}/messages/{id}/answer'],
    answerPayment: ['POST', '/v1/devices/{device}/messages/{id}/payment-answer'],
    approve: ['POST', '/v1/devices/{device}/messages/{id}/approve'],
    askAgain: ['POST', '/v1/devices/{device}/messages/{id}/ask-again'],
    callOff: ['POST', '/v1/devices/{device}/messages/{id}/call-off'],
    cancel: ['POST', '/v1/devices/{device}/messages/{id}/cancel'],
    comment: ['POST', '/v1/devices/{device}/messages/{id}/comments'],
    deleteForMe: ['POST', '/v1/devices/{device}/messages/{id}/delete-for-me'],
    edit: ['PUT', '/v1/devices/{device}/messages/{id}'],
    everywhere: ['GET', '/v1/messages'],
    file: ['GET', '/v1/devices/{device}/messages/{id}/file', true],
    fileLink: ['POST', '/v1/devices/{device}/messages/{id}/file-link'],
    forward: ['POST', '/v1/devices/{device}/messages/{id}/forward'],
    get: ['GET', '/v1/devices/{device}/messages/{id}'],
    list: ['GET', '/v1/devices/{device}/messages'],
    newId: ['GET', '/v1/devices/{device}/new-message-id'],
    order: ['GET', '/v1/devices/{device}/messages/{id}/order'],
    pin: ['POST', '/v1/devices/{device}/messages/{id}/pin'],
    planCall: ['POST', '/v1/devices/{device}/messages/scheduled-call'],
    played: ['POST', '/v1/devices/{device}/messages/{id}/played'],
    practice: ['POST', '/v1/devices/{device}/messages/practice'],
    press: ['POST', '/v1/devices/{device}/messages/{id}/press'],
    raw: ['GET', '/v1/devices/{device}/messages/{id}/raw'],
    react: ['PUT', '/v1/devices/{device}/messages/{id}/reaction'],
    reactions: ['GET', '/v1/devices/{device}/messages/{id}/reactions'],
    read: ['POST', '/v1/devices/{device}/messages/{id}/read'],
    receipts: ['GET', '/v1/devices/{device}/messages/{id}/receipts'],
    refuse: ['POST', '/v1/devices/{device}/messages/{id}/refuse'],
    report: ['POST', '/v1/devices/{device}/messages/{id}/report'],
    requestLocation: ['POST', '/v1/devices/{device}/messages/location-request'],
    requestPayment: ['POST', '/v1/devices/{device}/messages/payment-request'],
    requestPhone: ['POST', '/v1/devices/{device}/messages/phone-request'],
    revoke: ['DELETE', '/v1/devices/{device}/messages/{id}'],
    search: ['GET', '/v1/devices/{device}/messages/search'],
    send: ['POST', '/v1/devices/{device}/messages'],
    sendAlbum: ['POST', '/v1/devices/{device}/messages/album'],
    sendAudio: ['POST', '/v1/devices/{device}/messages/audio'],
    sendBill: ['POST', '/v1/devices/{device}/messages/bill'],
    sendButtons: ['POST', '/v1/devices/{device}/messages/buttons'],
    sendCarousel: ['POST', '/v1/devices/{device}/messages/carousel'],
    sendCatalog: ['POST', '/v1/devices/{device}/messages/catalog'],
    sendChannelAdminInvite: ['POST', '/v1/devices/{device}/messages/channel-admin-invite'],
    sendChannelInvite: ['POST', '/v1/devices/{device}/messages/channel-invite'],
    sendContacts: ['POST', '/v1/devices/{device}/messages/contacts'],
    sendDocument: ['POST', '/v1/devices/{device}/messages/document'],
    sendEvent: ['POST', '/v1/devices/{device}/messages/event'],
    sendFlow: ['POST', '/v1/devices/{device}/messages/flow'],
    sendGif: ['POST', '/v1/devices/{device}/messages/gif'],
    sendGroupInvite: ['POST', '/v1/devices/{device}/messages/group-invite'],
    sendImage: ['POST', '/v1/devices/{device}/messages/image'],
    sendInvoice: ['POST', '/v1/devices/{device}/messages/invoice'],
    sendLink: ['POST', '/v1/devices/{device}/messages/link'],
    sendList: ['POST', '/v1/devices/{device}/messages/list'],
    sendLiveLocation: ['POST', '/v1/devices/{device}/messages/live-location'],
    sendLocation: ['POST', '/v1/devices/{device}/messages/location'],
    sendOrder: ['POST', '/v1/devices/{device}/messages/order'],
    sendOrderStatus: ['POST', '/v1/devices/{device}/messages/order-status'],
    sendPoll: ['POST', '/v1/devices/{device}/messages/poll'],
    sendProduct: ['POST', '/v1/devices/{device}/messages/product'],
    sendProducts: ['POST', '/v1/devices/{device}/messages/products'],
    sendQuiz: ['POST', '/v1/devices/{device}/messages/quiz'],
    sendRaw: ['POST', '/v1/devices/{device}/messages/raw'],
    sendSticker: ['POST', '/v1/devices/{device}/messages/sticker'],
    sendTemplate: ['POST', '/v1/devices/{device}/messages/template'],
    sendText: ['POST', '/v1/devices/{device}/messages/text'],
    sendVideo: ['POST', '/v1/devices/{device}/messages/video'],
    sendVideoNote: ['POST', '/v1/devices/{device}/messages/video-note'],
    sendVoice: ['POST', '/v1/devices/{device}/messages/voice'],
    star: ['POST', '/v1/devices/{device}/messages/{id}/star'],
    story: ['GET', '/v1/devices/{device}/messages/{id}/story'],
    unpin: ['DELETE', '/v1/devices/{device}/messages/{id}/pin'],
    unreact: ['DELETE', '/v1/devices/{device}/messages/{id}/reaction'],
    unstar: ['DELETE', '/v1/devices/{device}/messages/{id}/star'],
    vote: ['PUT', '/v1/devices/{device}/messages/{id}/vote'],
    votes: ['GET', '/v1/devices/{device}/messages/{id}/votes'],
    waiting: ['GET', '/v1/approvals'],
    words: ['POST', '/v1/devices/{device}/messages/{id}/words'],
  },
  optOuts: {
    add: ['PUT', '/v1/devices/{device}/opt-outs/{contact}'],
    list: ['GET', '/v1/devices/{device}/opt-outs'],
    remove: ['DELETE', '/v1/devices/{device}/opt-outs/{contact}'],
  },
  plugins: {
    catalog: ['GET', '/v1/plugins/catalog'],
    delete: ['DELETE', '/v1/plugins/{id}'],
    get: ['GET', '/v1/plugins/{id}'],
    install: ['POST', '/v1/plugins'],
    list: ['GET', '/v1/plugins'],
    log: ['GET', '/v1/plugins/{id}/log'],
    update: ['PATCH', '/v1/plugins/{id}'],
  },
  privacy: {
    change: ['PUT', '/v1/devices/{device}/privacy/{setting}'],
    get: ['GET', '/v1/devices/{device}/privacy'],
    linkPreviews: ['PUT', '/v1/devices/{device}/privacy/link-previews'],
    newChatsDisappear: ['PUT', '/v1/devices/{device}/privacy/new-chats-disappear'],
  },
  profile: {
    devices: ['GET', '/v1/devices/{device}/profile/devices'],
    presence: ['PUT', '/v1/devices/{device}/profile/presence'],
    removeNote: ['DELETE', '/v1/devices/{device}/profile/note'],
    removePicture: ['DELETE', '/v1/devices/{device}/profile/picture'],
    setAbout: ['PUT', '/v1/devices/{device}/profile/about'],
    setName: ['PUT', '/v1/devices/{device}/profile/name'],
    setNote: ['PUT', '/v1/devices/{device}/profile/note'],
    setPicture: ['PUT', '/v1/devices/{device}/profile/picture'],
  },
  proxies: {
    add: ['POST', '/v1/proxies'],
    change: ['PUT', '/v1/proxies/{proxy}'],
    list: ['GET', '/v1/proxies'],
    remove: ['DELETE', '/v1/proxies/{proxy}'],
    test: ['POST', '/v1/proxies/{proxy}/test'],
  },
  quickReplies: {
    delete: ['DELETE', '/v1/devices/{device}/quick-replies/{id}'],
    save: ['PUT', '/v1/devices/{device}/quick-replies/{id}'],
  },
  relay: {
    connect: ['PUT', '/v1/devices/{device}/relay'],
    disconnect: ['DELETE', '/v1/devices/{device}/relay'],
    get: ['GET', '/v1/devices/{device}/relay'],
    receive: ['POST', '/v1/devices/{device}/relay/messages'],
    status: ['POST', '/v1/devices/{device}/relay/status'],
  },
  rules: {
    create: ['POST', '/v1/devices/{device}/rules'],
    delete: ['DELETE', '/v1/devices/{device}/rules/{id}'],
    get: ['GET', '/v1/devices/{device}/rules/{id}'],
    list: ['GET', '/v1/devices/{device}/rules'],
    test: ['POST', '/v1/devices/{device}/rules/test'],
    update: ['PATCH', '/v1/devices/{device}/rules/{id}'],
  },
  schedules: {
    cancel: ['POST', '/v1/devices/{device}/schedules/{id}/cancel'],
    create: ['POST', '/v1/devices/{device}/schedules'],
    get: ['GET', '/v1/devices/{device}/schedules/{id}'],
    list: ['GET', '/v1/devices/{device}/schedules'],
    pause: ['POST', '/v1/devices/{device}/schedules/{id}/pause'],
    resume: ['POST', '/v1/devices/{device}/schedules/{id}/resume'],
  },
  server: {
    audit: ['GET', '/v1/server/audit'],
    changeSettings: ['PATCH', '/v1/server/settings'],
    health: ['GET', '/v1/server/health'],
    info: ['GET', '/v1/server'],
    log: ['GET', '/v1/server/log'],
    metrics: ['GET', '/v1/server/metrics'],
    restart: ['POST', '/v1/server/restart'],
    settings: ['GET', '/v1/server/settings'],
    stats: ['GET', '/v1/server/stats'],
    update: ['POST', '/v1/server/update'],
  },
  speech: {
    say: ['POST', '/v1/speech'],
    voices: ['GET', '/v1/speech/voices'],
  },
  status: {
    delete: ['DELETE', '/v1/devices/{device}/status/{id}'],
    list: ['GET', '/v1/devices/{device}/status'],
    postImage: ['POST', '/v1/devices/{device}/status/image'],
    postText: ['POST', '/v1/devices/{device}/status/text'],
    postVideo: ['POST', '/v1/devices/{device}/status/video'],
    postVoice: ['POST', '/v1/devices/{device}/status/voice'],
    sendMore: ['POST', '/v1/devices/{device}/status/{id}/audience'],
  },
  templates: {
    delete: ['DELETE', '/v1/templates/{id}'],
    get: ['GET', '/v1/templates/{id}'],
    list: ['GET', '/v1/templates'],
    save: ['PUT', '/v1/templates/{id}'],
    send: ['POST', '/v1/devices/{device}/templates/{template}/send'],
  },
  webhooks: {
    create: ['POST', '/v1/webhooks'],
    delete: ['DELETE', '/v1/webhooks/{id}'],
    deliveries: ['GET', '/v1/webhooks/{id}/deliveries'],
    get: ['GET', '/v1/webhooks/{id}'],
    list: ['GET', '/v1/webhooks'],
    resend: ['POST', '/v1/deliveries/{id}/resend'],
    resendFailed: ['POST', '/v1/webhooks/{id}/resend'],
    sheetScript: ['POST', '/v1/webhooks/google-sheets-script'],
    test: ['POST', '/v1/webhooks/{id}/test'],
    update: ['PATCH', '/v1/webhooks/{id}'],
  },
  whatsapp: {
    bots: ['GET', '/v1/devices/{device}/whatsapp/bots'],
    node: ['POST', '/v1/devices/{device}/whatsapp/node'],
    query: ['POST', '/v1/devices/{device}/whatsapp/query'],
  },
};
