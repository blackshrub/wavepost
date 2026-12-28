//! Operations that are one question to WhatsApp: summary, name, route, permission, input and answer in one place.

use schemars::JsonSchema;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::types::*;
use super::{Done, Op, Scope, Verb, op};

/// An input that the engine can carry out.
pub trait Act: Serialize + DeserializeOwned + JsonSchema + Send + 'static {
    type Output: Serialize + DeserializeOwned + JsonSchema + Send + 'static;
    fn action(self) -> Action;
}

macro_rules! actions {
    (
        routes { $( #[doc = $summary:literal] $name:literal $verb:ident $path:literal $scope:ident
            $action:ident { $( $(#[$meta:meta])* $field:ident : $ty:ty ),* $(,)? } -> $output:ty; )* }
        parts { $( #[doc = $part_doc:literal]
            $part:ident { $( $(#[$pmeta:meta])* $pfield:ident : $pty:ty ),* $(,)? } -> $poutput:ty; )* }
    ) => {
        $(
            #[doc = $summary]
            #[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
            #[serde(deny_unknown_fields)]
            pub struct $action { $( $(#[$meta])* pub $field: $ty ),* }
            impl Act for $action {
                type Output = $output;
                fn action(self) -> Action { Action::$action(self) }
            }
        )*
        $(
            #[doc = $part_doc]
            #[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
            pub struct $part { $( $(#[$pmeta])* pub $pfield: $pty ),* }
            impl Act for $part {
                type Output = $poutput;
                fn action(self) -> Action { Action::$part(self) }
            }
        )*

        #[derive(Debug, Clone)]
        pub enum Action { $( $action($action), )* $( $part($part), )* }

        impl Action {
            pub fn name(&self) -> &'static str {
                match self { $( Self::$action(_) => $name, )* $( Self::$part(_) => stringify!($part), )* }
            }

            /// Whether an answer of the engine has the shape this action promises.
            pub fn fits(&self, answer: &Value) -> Result<(), serde_json::Error> {
                match self {
                    $( Self::$action(_) => <$output>::deserialize(answer).map(drop), )*
                    $( Self::$part(_) => <$poutput>::deserialize(answer).map(drop), )*
                }
            }
        }

        pub fn ops() -> Vec<Op> {
            vec![ $( op(
                $name, Verb::$verb, concat!("/devices/{device}", $path), Scope::$scope, $summary.trim_ascii(),
                |cx, input: $action| async move { cx.core.act(&cx.device, input).await },
            ) ),* ]
        }
    };
}

actions! {
    routes {
        // Groups
        /// List the groups this number is in.
        "groups.list" Get "/groups" Read GroupList {
            /// Also ask for the people, the settings and the dates.
            #[serde(default)]
            details: bool,
            /// Only groups with these words in their name.
            search: Option<String>,
            /// Only groups with this person in them.
            member: Option<Address>,
            /// 1 or more, in the order of their names. All of them when left out. A shorter answer is the last one.
            limit: Option<u32>,
            offset: Option<u32>,
        } -> Vec<Group>;
        /// Create a group. Whoever could not be added is named in `not_added`.
        "groups.create" Post "/groups" Manage GroupCreate {
            name: String,
            #[serde(default)]
            participants: Vec<Address>,
            description: Option<String>,
            /// Messages disappear after this many seconds: 86400, 604800 or 7776000.
            disappearing_seconds: Option<u32>,
            /// Put the new group in this community.
            community: Option<Address>,
            /// The settings to begin with.
            #[serde(default)]
            settings: GroupWishes,
        } -> Group;
        /// Read one group with its participants and settings.
        "groups.get" Get "/groups/{group}" Read GroupGet { group: Address } -> Group;
        /// Look at a group behind an invite link without joining it.
        "groups.preview" Get "/groups/preview" Read GroupPreview {
            /// The link, or only the code at its end.
            invite: String,
        } -> Group;
        /// Join a group with an invite link.
        "groups.join" Post "/groups/join" Manage GroupJoin { invite: String } -> Joined;
        /// Join a group with a private invitation that an admin sent to this number.
        "groups.join_private" Post "/groups/join-private" Manage GroupJoinPrivate {
            group: Address, code: String, expires_at: i64, admin: Address,
        } -> Joined;
        /// Leave a group.
        "groups.leave" Post "/groups/{group}/leave" Manage GroupLeave { group: Address } -> Done;
        /// Rename a group.
        "groups.rename" Put "/groups/{group}/name" Manage GroupRename { group: Address, name: String } -> Done;
        /// Change the description of a group. Leave the text empty to remove it.
        "groups.describe" Put "/groups/{group}/description" Manage GroupDescribe {
            group: Address, #[serde(default)] description: String,
        } -> Done;
        /// Read the address of a group's picture.
        "groups.picture" Get "/groups/{group}/picture" Read GroupPicture {
            group: Address, #[serde(default)] small: bool,
            /// Read the picture of the community itself.
            #[serde(default)] community: bool,
        } -> Picture;
        /// Change the picture of a group.
        "groups.set_picture" Put "/groups/{group}/picture" Manage GroupSetPicture {
            group: Address, picture: Media,
        } -> Done;
        /// Remove the picture of a group.
        "groups.remove_picture" Delete "/groups/{group}/picture" Manage GroupRemovePicture { group: Address } -> Done;
        /// Add people to a group.
        "groups.add" Post "/groups/{group}/participants" Manage GroupAdd {
            group: Address, participants: Vec<Address>,
        } -> Vec<Change>;
        /// Remove people from a group.
        "groups.remove" Post "/groups/{group}/participants/remove" Manage GroupRemove {
            group: Address, participants: Vec<Address>,
        } -> Vec<Change>;
        /// Make people admin of a group.
        "groups.promote" Post "/groups/{group}/participants/promote" Manage GroupPromote {
            group: Address, participants: Vec<Address>,
        } -> Vec<Change>;
        /// Take the admin role from people in a group.
        "groups.demote" Post "/groups/{group}/participants/demote" Manage GroupDemote {
            group: Address, participants: Vec<Address>,
        } -> Vec<Change>;
        /// List the people who asked to join a group.
        "groups.requests" Get "/groups/{group}/requests" Read GroupRequests { group: Address } -> Vec<JoinRequest>;
        /// Let people in who asked to join a group.
        "groups.approve" Post "/groups/{group}/requests/approve" Manage GroupApprove {
            group: Address, participants: Vec<Address>,
        } -> Vec<Change>;
        /// Refuse people who asked to join a group.
        "groups.reject" Post "/groups/{group}/requests/reject" Manage GroupReject {
            group: Address, participants: Vec<Address>,
        } -> Vec<Change>;
        /// Read the invite link of a group.
        "groups.invite" Get "/groups/{group}/invite" Read GroupInvite { group: Address } -> Invite;
        /// Replace the invite link of a group. The old link stops working.
        "groups.reset_invite" Post "/groups/{group}/invite/reset" Manage GroupResetInvite { group: Address } -> Invite;
        /// Change the settings of a group. Only the fields you send change.
        "groups.settings" Patch "/groups/{group}/settings" Manage GroupSettings {
            group: Address,
            only_admins_send: Option<bool>,
            only_admins_edit: Option<bool>,
            approve_members: Option<bool>,
            members_can_add: Option<bool>,
            members_can_share_link: Option<bool>,
            /// New members can read earlier messages.
            share_history: Option<bool>,
            block_frequently_forwarded: Option<bool>,
            /// Members can report messages to the admins.
            admin_reports: Option<bool>,
            /// Stop people from saving media and sharing messages outside the group.
            limit_sharing: Option<bool>,
            /// 0 turns disappearing messages off.
            disappearing_seconds: Option<u32>,
        } -> Done;
        /// Set the label that members see next to this number in a group.
        "groups.member_label" Put "/groups/{group}/member-label" Manage GroupMemberLabel {
            group: Address, #[serde(default)] label: String,
        } -> Done;
        /// List the messages that members reported to the admins.
        "groups.reports" Get "/groups/{group}/reports" Read GroupReports { group: Address } -> Vec<Report>;
        /// Report messages to the admins of a group.
        "groups.report" Post "/groups/{group}/reports" Manage GroupReport {
            group: Address, message_ids: Vec<String>,
        } -> Done;

        // Communities
        /// List the communities this number is in.
        "communities.list" Get "/communities" Read CommunityList {} -> Vec<Group>;
        /// Create a community.
        "communities.create" Post "/communities" Manage CommunityCreate {
            name: String,
            description: Option<String>,
            /// People need approval before they join.
            #[serde(default)]
            approve_members: bool,
            /// Members may add groups without being admin.
            #[serde(default)]
            members_can_add_groups: bool,
        } -> Group;
        /// Close a community. Its groups stay.
        "communities.close" Delete "/communities/{community}" Delete CommunityClose { community: Address } -> Done;
        /// List the groups of a community.
        "communities.groups" Get "/communities/{community}/groups" Read CommunityGroups {
            community: Address,
        } -> Vec<Group>;
        /// Move existing groups into a community.
        "communities.link" Post "/communities/{community}/groups" Manage CommunityLink {
            community: Address, groups: Vec<Address>,
        } -> Linked;
        /// Take groups out of a community.
        "communities.unlink" Post "/communities/{community}/groups/unlink" Manage CommunityUnlink {
            community: Address,
            groups: Vec<Address>,
            /// Also remove people who are in none of the other groups.
            #[serde(default)]
            remove_orphans: bool,
        } -> Linked;
        /// Join a group of a community this number is in.
        "communities.join_group" Post "/communities/{community}/groups/{group}/join" Manage CommunityJoinGroup {
            community: Address, group: Address,
        } -> Group;
        /// List everyone in the groups of a community.
        "communities.participants" Get "/communities/{community}/participants" Read CommunityParticipants {
            community: Address,
        } -> Vec<Participant>;
        /// Add people to a community. They land in its announcement group.
        "communities.add" Post "/communities/{community}/participants" Manage CommunityAdd {
            community: Address, participants: Vec<Address>,
        } -> Vec<Change>;
        /// Remove people from a community and all its groups.
        "communities.remove" Post "/communities/{community}/participants/remove" Manage CommunityRemove {
            community: Address, participants: Vec<Address>,
        } -> Vec<Change>;
        /// Make people admins of a community.
        "communities.promote" Post "/communities/{community}/admins" Manage CommunityPromote {
            community: Address, participants: Vec<Address>,
        } -> Vec<Change>;
        /// Take the admin rights of a community from people.
        "communities.demote" Post "/communities/{community}/admins/demote" Manage CommunityDemote {
            community: Address, participants: Vec<Address>,
        } -> Vec<Change>;


        // Contacts
        /// Check which numbers are on WhatsApp.
        "contacts.check" Post "/contacts/check" Read ContactCheck {
            /// At most 500 at a time.
            phones: Vec<Address>,
        } -> Vec<Checked>;
        /// Read what WhatsApp shows about a person: about text, business name and devices.
        "contacts.info" Get "/contacts/{contact}/info" Read ContactInfo { contact: Address } -> Person;
        /// Read the address of a person's profile picture.
        "contacts.picture" Get "/contacts/{contact}/picture" Read ContactPicture {
            contact: Address, #[serde(default)] small: bool,
        } -> Picture;
        /// Save a person in the address book of this number.
        "contacts.save" Put "/contacts/{contact}" Manage ContactSave {
            contact: Address,
            name: String,
            first_name: Option<String>,
            /// Also save it in the address book of the phone.
            #[serde(default)]
            on_phone: bool,
        } -> Done;
        /// Remove a person from the address book of this number.
        "contacts.remove" Delete "/contacts/{contact}" Manage ContactRemove { contact: Address } -> Done;
        /// Find a person by WhatsApp username.
        "contacts.by_username" Get "/usernames/{username}" Read ContactByUsername {
            username: String, key: Option<String>,
        } -> Found;
        /// List the blocked people.
        "contacts.blocked" Get "/blocks" Read ContactBlocked {} -> Vec<Blocked>;
        /// Block a person.
        "contacts.block" Post "/contacts/{contact}/block" Privacy ContactBlock { contact: Address } -> Done;
        /// Unblock a person.
        "contacts.unblock" Delete "/contacts/{contact}/block" Privacy ContactUnblock { contact: Address } -> Done;
        /// Follow when a person is online, told as `presence` events while your number shows as online too.
        "contacts.watch" Post "/contacts/{contact}/watch" Read ContactWatch { contact: Address } -> Done;
        /// Stop following when a person is online.
        "contacts.unwatch" Delete "/contacts/{contact}/watch" Read ContactUnwatch { contact: Address } -> Done;
        /// Hide the statuses of a person.
        "contacts.mute_status" Post "/contacts/{contact}/status-mute" Manage ContactMuteStatus {
            contact: Address,
        } -> Done;
        /// Show the statuses of a person again.
        "contacts.unmute_status" Delete "/contacts/{contact}/status-mute" Manage ContactUnmuteStatus {
            contact: Address,
        } -> Done;

        // Profile
        /// Change the name other people see.
        "profile.set_name" Put "/profile/name" Privacy ProfileSetName { name: String } -> Done;
        /// Change the about text.
        "profile.set_about" Put "/profile/about" Privacy ProfileSetAbout { #[serde(default)] about: String } -> Done;
        /// Set a short text status with an emoji that can end by itself.
        "profile.set_note" Put "/profile/note" Privacy ProfileSetNote {
            text: String, emoji: Option<String>, ends_after_seconds: Option<u64>,
        } -> Done;
        /// Remove the short text status.
        "profile.remove_note" Delete "/profile/note" Privacy ProfileRemoveNote {} -> Done;
        /// Change the profile picture.
        "profile.set_picture" Put "/profile/picture" Privacy ProfileSetPicture { picture: Media } -> Done;
        /// Remove the profile picture.
        "profile.remove_picture" Delete "/profile/picture" Privacy ProfileRemovePicture {} -> Done;
        /// Show this number as online or offline. While it is online, its phone stays silent for new messages.
        "profile.presence" Put "/profile/presence" Privacy ProfilePresence { presence: Presence } -> Done;

        /// Ask WhatsApp how many new chats this number may still start, and whether and until when it refuses them.
        "devices.new_chat_limit" Get "/new-chat-limit" Read DeviceNewChatLimit {} -> NewChatLimit;
        /// Fetch the chats, contacts, labels and settings of the phone again, when they went out of step.
        "devices.resync" Post "/resync" Manage DeviceResync {
            /// Only the changes since the last time, instead of everything.
            #[serde(default)]
            only_new: bool,
        } -> Resynced;

        // Privacy
        /// List the phone and the programs that are linked to this number. WhatsApp tells their numbers, not their names.
        "profile.devices" Get "/profile/devices" Read ProfileDevices {} -> Vec<LinkedDevice>;
        /// Read who can see what of this number.
        "privacy.get" Get "/privacy" Read PrivacyGet {} -> Privacy;
        /// Change who can see or do one thing.
        "privacy.change" Put "/privacy/{setting}" Privacy PrivacyChange {
            setting: PrivacySetting, value: PrivacyValue,
        } -> Done;
        /// Set the timer that new chats begin with. 0 lets messages stay.
        "privacy.new_chats_disappear" Put "/privacy/new-chats-disappear" Privacy PrivacyNewChats {
            /// 0, 86400, 604800 or 7776000.
            seconds: u32,
        } -> Done;
        /// Choose whether the phone and all linked devices of this number make previews of links.
        "privacy.link_previews" Put "/privacy/link-previews" Privacy PrivacyLinkPreviews { on: bool } -> Done;

        // Business
        /// Read the business profile of a contact or of this number.
        "business.get" Get "/business/{business}" Read BusinessGet { business: Address } -> Business;
        /// Change the business profile of this number. Only the fields you send change.
        "business.change" Patch "/business" Privacy BusinessChange {
            description: Option<String>,
            email: Option<String>,
            address: Option<String>,
            websites: Option<Vec<String>>,
            /// Whether people can put products in a cart and order them.
            cart: Option<bool>,
            /// The ids of what kind of business this is, as in `business.get`.
            categories: Option<Vec<String>>,
            /// When the business is open. An empty list takes the hours away.
            hours: Option<Vec<NewOpening>>,
            /// The time zone of the hours, such as `Europe/London`.
            timezone: Option<String>,
            /// A line below the hours, such as "Closed on holidays".
            hours_note: Option<String>,
            latitude: Option<f64>,
            longitude: Option<f64>,
        } -> Done;
        /// Add a product to the catalog of this number. The first one makes the catalog too.
        "business.add_product" Post "/business/products" Privacy BusinessAddProduct {
            name: String,
            /// 1 to 10 pictures, the first one is the cover. WhatsApp takes no product without a picture.
            pictures: Vec<Media>,
            description: Option<String>,
            /// Page of the product in your shop.
            url: Option<String>,
            /// The number your business uses for it. No two products share one.
            code: Option<String>,
            /// Such as `12.5`. A product may go without a price.
            price: Option<f64>,
            sale_price: Option<f64>,
            /// Three letters, such as `USD`. Needed with a price.
            currency: Option<String>,
            /// Keep it in the catalog without showing it to anybody.
            hidden: Option<bool>,
        } -> Product;
        /// Change, hide or show a product of this number. Only the fields you send change.
        "business.change_product" Patch "/business/products/{product}" Privacy BusinessChangeProduct {
            product: String,
            name: Option<String>,
            /// Takes the place of all present pictures.
            pictures: Option<Vec<Media>>,
            /// An empty text takes it away. The same goes for `url` and `code`.
            description: Option<String>,
            url: Option<String>,
            code: Option<String>,
            /// 0 takes the price away.
            price: Option<f64>,
            /// 0 ends the sale.
            sale_price: Option<f64>,
            currency: Option<String>,
            hidden: Option<bool>,
        } -> Product;
        /// Delete a product from the catalog of this number.
        "business.delete_product" Delete "/business/products/{product}" Privacy BusinessDeleteProduct {
            product: String,
        } -> Done;
        /// Put products of this number together under one name.
        "business.add_collection" Post "/business/collections" Privacy BusinessAddCollection {
            /// At most 30 characters.
            name: String,
            /// The ids of the products.
            products: Vec<String>,
        } -> CollectionState;
        /// Rename a collection of this number, or put products in and take them out.
        "business.change_collection" Patch "/business/collections/{collection}" Privacy BusinessChangeCollection {
            collection: String,
            name: Option<String>,
            /// Ids of products to put in.
            #[serde(default)]
            add: Vec<String>,
            /// Ids of products to take out.
            #[serde(default)]
            remove: Vec<String>,
        } -> CollectionState;
        /// Delete a collection of this number. Its products stay in the catalog.
        "business.delete_collection" Delete "/business/collections/{collection}" Privacy BusinessDeleteCollection {
            collection: String,
        } -> Done;
        /// List the products a business sells on WhatsApp.
        "business.products" Get "/business/{business}/products" Read BusinessProducts {
            business: Address,
            /// 1 to 100, 20 when left out.
            limit: Option<u32>,
            /// `next` of the previous page.
            after: Option<String>,
        } -> Products;
        /// List the collections of a business with their products.
        "business.collections" Get "/business/{business}/collections" Read BusinessCollections {
            business: Address,
            /// 1 to 100, 20 when left out.
            limit: Option<u32>,
            after: Option<String>,
            /// How many products of each collection, 1 to 500. 50 when left out.
            products_limit: Option<u32>,
        } -> Collections;
        /// Read what someone ordered. The order message holds the `order` id and the `token`.
        "business.order" Get "/business/{business}/orders/{order}" Read BusinessOrder {
            business: Address, order: String, token: String,
        } -> Order;
        /// Remove the cover photo of the business profile, named by the id that WhatsApp gave it.
        "business.remove_cover" Delete "/business/cover/{photo}" Privacy BusinessRemoveCover { photo: String } -> Done;

        // Calls
        /// Make a link that starts a call for whoever opens it.
        "calls.link" Post "/calls/link" Send CallLink { #[serde(default)] video: bool } -> Link;

        // Channels
        /// List the channels this number follows or owns.
        "channels.list" Get "/channels" Read ChannelList {} -> Vec<Channel>;
        /// Create a channel.
        "channels.create" Post "/channels" Manage ChannelCreate {
            name: String, description: Option<String>,
        } -> Channel;
        /// Read one channel.
        "channels.get" Get "/channels/{channel}" Read ChannelGet { channel: Address } -> Channel;
        /// Look at a channel behind a link without following it.
        "channels.preview" Get "/channels/preview" Read ChannelPreview { invite: String } -> Channel;
        /// Change the name or description of a channel.
        "channels.update" Patch "/channels/{channel}" Manage ChannelUpdate {
            channel: Address, name: Option<String>, description: Option<String>,
        } -> Channel;
        /// Delete a channel for everyone.
        "channels.delete" Delete "/channels/{channel}" Delete ChannelDelete { channel: Address } -> Done;
        /// Change the picture of a channel.
        "channels.set_picture" Put "/channels/{channel}/picture" Manage ChannelSetPicture {
            channel: Address, picture: Media,
        } -> Channel;
        /// Remove the picture of a channel.
        "channels.remove_picture" Delete "/channels/{channel}/picture" Manage ChannelRemovePicture {
            channel: Address,
        } -> Channel;
        /// Follow a channel.
        "channels.follow" Post "/channels/{channel}/follow" Manage ChannelFollow { channel: Address } -> Channel;
        /// Stop following a channel.
        "channels.unfollow" Delete "/channels/{channel}/follow" Manage ChannelUnfollow { channel: Address } -> Done;
        /// Turn notifications of a channel off.
        "channels.mute" Post "/channels/{channel}/mute" Manage ChannelMute { channel: Address } -> Done;
        /// Turn notifications of a channel on.
        "channels.unmute" Delete "/channels/{channel}/mute" Manage ChannelUnmute { channel: Address } -> Done;
        /// Read the messages of a channel, newest first.
        "channels.messages" Get "/channels/{channel}/messages" Read ChannelMessages {
            channel: Address,
            /// 1 to 100, 50 when left out.
            limit: Option<u32>,
            /// Only messages before this `server_id`.
            before: Option<u64>,
        } -> Vec<ChannelMessage>;
        /// React to a message in a channel. An empty emoji takes the reaction back.
        "channels.react" Post "/channels/{channel}/messages/{server_id}/reaction" Send ChannelReact {
            channel: Address, server_id: u64, #[serde(default)] emoji: String,
        } -> Done;
        /// Find public channels by words, or browse them.
        "channels.directory" Get "/channels/directory" Read ChannelDirectory {
            /// Words to search for. Without them the channels of `view` are listed.
            query: Option<String>,
            #[serde(default)]
            view: DirectoryView,
            /// Two letters each, such as ID or US. Only for browsing.
            #[serde(default)]
            countries: Vec<String>,
            #[serde(default)]
            categories: Vec<ChannelCategory>,
            /// 1 to 100, 50 when left out.
            limit: Option<u32>,
            /// `next` of the previous page.
            after: Option<String>,
        } -> Directory;
        /// Read how the views and reactions of a channel's messages changed.
        "channels.counts" Get "/channels/{channel}/counts" Read ChannelCounts {
            channel: Address,
            /// Only messages after this `server_id`.
            after: u64,
            /// 1 to 100, 50 when left out.
            limit: Option<u32>,
            /// Only changes since this time, in Unix seconds.
            since: Option<i64>,
        } -> Vec<ChannelMessage>;
        /// List the followers of a channel this number runs.
        "channels.followers" Get "/channels/{channel}/followers" Read ChannelFollowers {
            channel: Address,
            /// 1 to 1000, 100 when left out.
            limit: Option<u32>,
        } -> Vec<Follower>;
        /// Give a channel to one of its admins.
        "channels.transfer" Post "/channels/{channel}/owner" Manage ChannelTransfer {
            channel: Address, user: Address,
        } -> Done;
        /// Take the admin role from a person in a channel.
        "channels.demote" Post "/channels/{channel}/admins/demote" Manage ChannelDemote {
            channel: Address, user: Address,
        } -> Done;
        /// Allow a person to become an admin of a channel. Send them the answer with `messages.send_channel_admin_invite`.
        "channels.invite_admin" Post "/channels/{channel}/admins/invites" Manage ChannelInviteAdmin {
            channel: Address, user: Address,
        } -> AdminInvite;
        /// Take back such an invitation.
        "channels.uninvite_admin" Delete "/channels/{channel}/admins/invites/{user}" Manage ChannelUninviteAdmin {
            channel: Address, user: Address,
        } -> Done;
        /// Accept an invitation to become an admin of a channel.
        "channels.become_admin" Post "/channels/{channel}/admins/accept" Manage ChannelBecomeAdmin {
            channel: Address,
        } -> Done;
        /// Read how many admins a channel has, and how this number shows itself as one of them.
        "channels.admins" Get "/channels/{channel}/admins" Read ChannelAdmins { channel: Address } -> ChannelTeam;
        /// Count posts of a channel as seen by this number.
        "channels.seen" Post "/channels/{channel}/seen" Manage ChannelSeen {
            channel: Address,
            /// The `server_id` of each post.
            posts: Vec<u64>,
        } -> Done;

        // Labels and quick replies
        /// List the labels and the chats that carry them.
        "labels.list" Get "/labels" Read LabelList {} -> Vec<Label>;
        /// Create a label, or change the one with this id.
        "labels.save" Put "/labels/{label}" Manage LabelSave {
            label: String,
            name: String,
            /// One of WhatsApp's 20 colours, 0 to 19. Left out, a label keeps the one it has.
            color: Option<i32>,
        } -> Done;
        /// Delete a label.
        "labels.delete" Delete "/labels/{label}" Manage LabelDelete { label: String } -> Done;
        /// Put a label on a chat.
        "labels.add" Post "/labels/{label}/chats/{chat}" Manage LabelAdd { label: String, chat: Address } -> Done;
        /// Take a label off a chat.
        "labels.take" Delete "/labels/{label}/chats/{chat}" Manage LabelTake { label: String, chat: Address } -> Done;
        /// Save a quick reply that also appears in WhatsApp Business.
        "quick_replies.save" Put "/quick-replies/{id}" Manage QuickReplySave {
            id: String, shortcut: String, message: String, #[serde(default)] keywords: Vec<String>,
        } -> Done;
        /// Delete a quick reply.
        "quick_replies.delete" Delete "/quick-replies/{id}" Manage QuickReplyDelete { id: String } -> Done;

        // Chats
        /// Show that this number is typing or recording in a chat.
        "chats.typing" Post "/chats/{chat}/typing" Send ChatTyping {
            chat: Address,
            state: Typing,
            /// Keep showing it this long, at most 600. The next message to this chat, or `stopped`, ends it. Without this
            /// WhatsApp takes it away after some twenty seconds.
            #[serde(default)]
            seconds: Option<u32>,
        } -> Done;
        /// Archive a chat.
        "chats.archive" Post "/chats/{chat}/archive" Manage ChatArchive { chat: Address } -> Done;
        /// Take a chat out of the archive.
        "chats.unarchive" Delete "/chats/{chat}/archive" Manage ChatUnarchive { chat: Address } -> Done;
        /// Pin a chat to the top.
        "chats.pin" Post "/chats/{chat}/pin" Manage ChatPin { chat: Address } -> Done;
        /// Unpin a chat.
        "chats.unpin" Delete "/chats/{chat}/pin" Manage ChatUnpin { chat: Address } -> Done;
        /// Mute a chat, for ever or for a number of seconds.
        "chats.mute" Post "/chats/{chat}/mute" Manage ChatMute { chat: Address, seconds: Option<u32> } -> Done;
        /// Unmute a chat.
        "chats.unmute" Delete "/chats/{chat}/mute" Manage ChatUnmute { chat: Address } -> Done;
        /// Move a chat to the locked chats.
        "chats.lock" Post "/chats/{chat}/lock" Privacy ChatLock { chat: Address } -> Done;
        /// Take a chat out of the locked chats.
        "chats.unlock" Delete "/chats/{chat}/lock" Privacy ChatUnlock { chat: Address } -> Done;
        /// Mark a chat as read. Read receipts are a separate operation, `messages.read`.
        "chats.read" Delete "/chats/{chat}/unread" Manage ChatRead { chat: Address } -> Done;
        /// Mark a chat as unread.
        "chats.unread" Post "/chats/{chat}/unread" Manage ChatUnread { chat: Address } -> Done;
        /// Remove the messages of a chat on all devices of this number.
        "chats.clear" Post "/chats/{chat}/clear" Delete ChatClear {
            chat: Address, #[serde(default)] keep_starred: bool, #[serde(default)] keep_media: bool,
        } -> Done;
        /// Delete a chat on all devices of this number.
        "chats.delete" Delete "/chats/{chat}" Delete ChatDelete {
            chat: Address, #[serde(default)] keep_media: bool,
        } -> Done;
        /// Set how long messages in a chat stay. 0 keeps them.
        "chats.disappearing" Put "/chats/{chat}/disappearing" Manage ChatDisappearing {
            chat: Address, seconds: u32,
        } -> Done;
        // What no other operation covers
        /// List the AI bots that WhatsApp itself offers.
        "whatsapp.bots" Get "/whatsapp/bots" Read WhatsAppBots {} -> Vec<WhatsAppBot>;
        /// Send a piece of WhatsApp's own protocol. For an `iq` the answer comes back.
        "whatsapp.node" Post "/whatsapp/node" Admin WhatsAppNode { node: Node } -> NodeAnswer;
        /// Ask WhatsApp a question by the number of its document, or change something with it.
        "whatsapp.query" Post "/whatsapp/query" Admin WhatsAppQuery {
            /// The number of the document, such as `9926858900719341`.
            document: String,
            /// What the document is called.
            #[serde(default)]
            name: Option<String>,
            #[serde(default)]
            variables: Value,
        } -> Value;
    }
    parts {
        /// Report a person to WhatsApp with a message of theirs.
        ReportSpam {
            contact: String, id: String, at: i64, raw: Option<Vec<u8>>, group: Option<String>, group_name: Option<String>,
            what: Reported,
        } -> Done;
        /// Change the text of a message this number sent.
        Edit { key: Key, text: String, raw: Option<Vec<u8>>, mentions: Vec<Address>, mention_all: bool } -> Sent;
        /// Delete a message for everyone.
        Revoke { key: Key } -> Sent;
        /// Delete a message on the devices of this number only.
        DeleteForMe { key: Key, sent_at: i64, keep_media: bool } -> Done;
        /// React to a message. An empty emoji takes the reaction back.
        React {
            key: Key, emoji: String,
            /// The number of a post in a channel, when it is known.
            #[serde(default)] server_id: Option<u64>,
        } -> Sent;
        /// Vote in a poll. The options replace an earlier vote, and none takes it back.
        Vote { question: Question, options: Vec<String> } -> Sent;
        /// Answer an invitation to an event.
        AnswerEvent { question: Question, answer: Going, guests: Option<u32> } -> Sent;
        /// Call off an event that this number sent.
        CallOffEvent { question: Question } -> Sent;
        /// Call off a planned call that this number sent.
        CallOffCall { key: Key } -> Sent;
        /// Say no to a request for money, or take back the own one.
        AnswerPayment { key: Key, answer: PaymentAnswer } -> Sent;
        /// Comment on a post in an announcement group.
        Comment { key: Key, text: String } -> Sent;
        /// Ask the phone for a message that could not be read here.
        AskAgain { key: Key, at: i64 } -> Done;
        /// Put a label on one message, or take it off.
        LabelMessage { label: String, chat: String, id: String, on: bool } -> Done;
        /// Star or unstar a message.
        Star { key: Key, on: bool } -> Done;
        /// Pin a message in its chat for a number of seconds, or unpin it.
        PinMessage { key: Key, seconds: Option<u32> } -> Sent;
        /// Send read receipts.
        MarkRead { chat: String, sender: Option<String>, ids: Vec<String>, played: bool } -> Done;
        /// Decline a call that is ringing.
        Decline { call: String, from: String, creator: String } -> Done;
        /// Ask the phone for older messages. They arrive later.
        AskHistory { chat: String, id: String, from_me: bool, at: i64, count: u32 } -> Done;
        /// Receive views and reactions of a channel live for a few minutes.
        ChannelLive { channel: Address } -> ChannelLiveFor;
        /// One message of a channel as WhatsApp sent it, to fetch its file.
        ChannelRaw { channel: Address, server_id: u64 } -> RawMessage;
        /// Delete a status update for everyone who got it.
        StatusRevoke { id: String, audience: Vec<Address> } -> Sent;
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct ChannelLiveFor {
    /// How long the live updates keep coming.
    pub seconds: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct RawMessage {
    pub id: Option<String>,
    /// The kind of message in GOWA's words.
    pub kind: String,
    pub name: Option<String>,
    pub mime: Option<String>,
    pub raw: Vec<u8>,
}

impl Action {
    /// The files this action carries, so they can be fetched before the engine is asked.
    pub fn media(&mut self) -> &mut [Media] {
        use std::slice::from_mut;
        match self {
            Self::GroupSetPicture(a) => from_mut(&mut a.picture),
            Self::ProfileSetPicture(a) => from_mut(&mut a.picture),
            Self::ChannelSetPicture(a) => from_mut(&mut a.picture),
            Self::BusinessAddProduct(a) => &mut a.pictures,
            Self::BusinessChangeProduct(a) => a.pictures.as_deref_mut().unwrap_or_default(),
            _ => &mut [],
        }
    }
}
