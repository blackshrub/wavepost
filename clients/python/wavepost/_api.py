# Made by clients/make.mjs from /v1/openapi.json. Do not change it by hand.
# mypy: disable-error-code="no-any-return"
from __future__ import annotations

from http.client import HTTPResponse
from typing import TYPE_CHECKING, Any, Dict, List, Literal

from ._gateway import UNSET, Gateway, Methods

if TYPE_CHECKING:
    from .types import *


class BlastsApi(Methods):
    def cancel(self, *, device: str, id: str, idempotency_key: str | None = None) -> Blast:
        """End a blast. Nobody else gets it.

        device: The id of a device, or `default` for the only one there is.
        id: The id of the blast, from the answer to `blasts.create`.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/blasts/{id}/cancel", locals())

    def create(self, *, device: str, content: Content, name: str, check_numbers: bool = UNSET, csv: str | None = UNSET, follow_up: str | None = UNSET, interval_seconds: int | None = UNSET, labels: List[str] = UNSET, recipients: List[Person] = UNSET, sheet: SheetTab | None = UNSET, skip_blasts: List[str] = UNSET, starts_at: int | None = UNSET, idempotency_key: str | None = None) -> Blast:
        """Send one message to many people with a pause between them. Only write to people who agreed to it.

        device: The id of a device, or `default` for the only one there is.
        content: Every text in it may hold places such as `{{name}}`. `{{phone}}` always works.
        name: What you call the blast in lists.
        check_numbers: Leave out numbers that are not on WhatsApp instead of trying them.
        csv: A table with a header line. The column `phone` is needed, every other column fills the place of its name.
        follow_up: The follow-up that starts for each person who got the message. Its first wait begins then.
        interval_seconds: The pause between two people, 1 to 86400. 5 when left out. Some variation is added.
        labels: Everyone in the chats with one of these labels, by id or name, beside the people named here. `{{name}}` is the name you know them by.
        recipients: The people, or use `csv`.
        sheet: Or a tab of a Google Sheet that is connected with a webhook. It is read once, now.
        skip_blasts: Ids of earlier blasts. Whoever got one of them, or is still in its line, is left out of this one.
        starts_at: Unix time in seconds. Starts now when left out.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/blasts", locals())

    def get(self, *, device: str, id: str) -> Blast:
        """Read how far a blast got.

        device: The id of a device, or `default` for the only one there is.
        id: The id of the blast, from the answer to `blasts.create`.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/blasts/{id}", locals())

    def list(self, *, device: str, status: str | None = UNSET) -> List[Blast]:
        """List the blasts with how far they got, newest first.

        device: The id of a device, or `default` for the only one there is.
        status: Only blasts in this state.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/blasts", locals())

    def pause(self, *, device: str, id: str, idempotency_key: str | None = None) -> Blast:
        """Pause a blast.

        device: The id of a device, or `default` for the only one there is.
        id: The id of the blast, from the answer to `blasts.create`.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/blasts/{id}/pause", locals())

    def preview(self, *, device: str, content: Content, name: str, check_numbers: bool = UNSET, csv: str | None = UNSET, follow_up: str | None = UNSET, interval_seconds: int | None = UNSET, labels: List[str] = UNSET, recipients: List[Person] = UNSET, sheet: SheetTab | None = UNSET, skip_blasts: List[str] = UNSET, starts_at: int | None = UNSET, idempotency_key: str | None = None) -> Preview:
        """Check a list of people and see the first messages, without sending anything.

        device: The id of a device, or `default` for the only one there is.
        content: Every text in it may hold places such as `{{name}}`. `{{phone}}` always works.
        name: What you call the blast in lists.
        check_numbers: Leave out numbers that are not on WhatsApp instead of trying them.
        csv: A table with a header line. The column `phone` is needed, every other column fills the place of its name.
        follow_up: The follow-up that starts for each person who got the message. Its first wait begins then.
        interval_seconds: The pause between two people, 1 to 86400. 5 when left out. Some variation is added.
        labels: Everyone in the chats with one of these labels, by id or name, beside the people named here. `{{name}}` is the name you know them by.
        recipients: The people, or use `csv`.
        sheet: Or a tab of a Google Sheet that is connected with a webhook. It is read once, now.
        skip_blasts: Ids of earlier blasts. Whoever got one of them, or is still in its line, is left out of this one.
        starts_at: Unix time in seconds. Starts now when left out.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/blasts/preview", locals())

    def recipients(self, *, device: str, id: str, after: int = UNSET, limit: int | None = UNSET, status: str | None = UNSET) -> List[Recipient]:
        """List the people of a blast and what happened to each message.

        device: The id of a device, or `default` for the only one there is.
        id: The id of the blast, from the answer to `blasts.create`.
        after: Continue after the `n` of the last one you have.
        limit: 1 to 1000, 100 when left out.
        status: Only people whose message is in this state.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/blasts/{id}/recipients", locals())

    def resume(self, *, device: str, id: str, idempotency_key: str | None = None) -> Blast:
        """Continue a paused blast.

        device: The id of a device, or `default` for the only one there is.
        id: The id of the blast, from the answer to `blasts.create`.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/blasts/{id}/resume", locals())

    def retry(self, *, device: str, id: str, idempotency_key: str | None = None) -> Blast:
        """Send a blast once more to everyone it failed for. Nobody who got it gets it twice.

        device: The id of a device, or `default` for the only one there is.
        id: The id of the blast, from the answer to `blasts.create`.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/blasts/{id}/retry", locals())


class BotsApi(Methods):
    def conversation(self, *, device: str, chat: str) -> Talk:
        """Read where a bot and one chat stand.

        device: The id of a device, or `default` for the only one there is.
        chat: Who gets a message: a phone number with country code, a username such as `@demo`, or the address of a group or channel.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/bot-conversations/{chat}", locals())

    def conversations(self, *, device: str, bot: str | None = UNSET, chat: str | None = UNSET, limit: int | None = UNSET, paused: bool | None = UNSET) -> List[Talk]:
        """List the chats that a bot talks in, or is paused in.

        device: The id of a device, or `default` for the only one there is.
        bot: Only the chats of this bot.
        chat: Only this chat. The answer is empty when no bot was there.
        limit: 1 to 500, 100 when left out. The latest come first.
        paused: `true` gives the chats that wait for a person, `false` those where a bot talks.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/bot-conversations", locals())

    def create(self, *, device: str, chats: Where = UNSET, choices: Choices = UNSET, collect_seconds: int = UNSET, end_mark: str | None = UNSET, ends_after_minutes: int = UNSET, except_: List[Address] = UNSET, gateway_url: str | None = UNSET, goodbye: str | None = UNSET, hours: Hours | None = UNSET, listen: Listen | None = UNSET, match: Match = UNSET, most_answers_per_hour: int = UNSET, name: str = UNSET, nudge: Nudge | None = UNSET, on_failure: str | None = UNSET, only: List[Address] = UNSET, only_when_named: bool = UNSET, only_when_they_start: bool = UNSET, pause_words: List[str] = UNSET, paused: bool = UNSET, person_mark: str | None = UNSET, person_words: List[str] = UNSET, quiet_minutes_after_person: int = UNSET, reactions: bool = UNSET, restart_after_minutes: int = UNSET, resume_words: List[str] = UNSET, service: Service = UNSET, split: bool = UNSET, stop_words: List[str] = UNSET, typing: bool = UNSET, typing_seconds: int = UNSET, variables: Dict[str, Any] = UNSET, words: List[str] = UNSET, idempotency_key: str | None = None) -> Bot:
        """Let a program answer the people who write: your own, n8n, Typebot, Dify, Flowise, OpenAI, Langflow, Dialogflow and more.

        device: The id of a device, or `default` for the only one there is.
        chats: Where the bot answers: `direct` for chats with one person, `groups` or `everywhere`.
        collect_seconds: Wait until the person wrote nothing for so many seconds, and give the bot everything at once. At most 60.
        end_mark: Words in an answer of the bot that end the conversation, such as `#end`. The person does not see them.
        ends_after_minutes: A conversation ends when nobody wrote for so many minutes. 1440 when left out, 0 means never.
        except_: Never these people and groups.
        gateway_url: Where the bot's program reaches this gateway, such as `https://whatsapp.example.com`. With it the bot gets links to the files people send. They work for a day and need no key.
        goodbye: Sent when a conversation ends by a word or by silence.
        match: `contains` one of the words, is `exact` one of them, `starts_with` one, or fits a `pattern`, a regular expression.
        most_answers_per_hour: More answers than this to one chat within an hour look like two robots that talk to each other, and the bot goes quiet there for an hour. 100 when left out, 0 means no limit.
        name: What you call the bot in lists. Customers do not see it.
        on_failure: Sent when the bot cannot answer.
        only: Only these people and groups.
        only_when_named: In a group, answer only when somebody mentions this number or replies to it.
        only_when_they_start: Stay silent where your side wrote the first message of the last 24 hours.
        pause_words: When your side writes exactly one of these in a chat, the bot is quiet there until it is resumed.
        paused: The bot stays and answers nobody.
        person_mark: Words in an answer of the bot that call a person, such as `#person`. The person does not see them.
        person_words: Whoever writes exactly one of these gets a person. The bot is quiet from then on.
        quiet_minutes_after_person: So long the bot is quiet in a chat after a person of your side wrote there or was called. 60 when left out, 0 means it goes on at once, -1 means until it is resumed.
        reactions: Give emoji reactions to the bot too.
        restart_after_minutes: A new conversation starts no sooner than so many minutes after the last one ended.
        resume_words: When your side writes exactly one of these in a chat, the bot answers there again.
        service: The program that answers.
        split: Every paragraph becomes its own message.
        stop_words: Whoever writes exactly one of these ends the conversation.
        typing: Show "typing" while the bot thinks.
        typing_seconds: Show "typing" for so many seconds before each message of the answer. At most 30.
        variables: Your own values for the bot, next to what it knows about the person.
        words: Words that start it. Empty means every message. Bots with words come before bots without.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/bots", locals())

    def delete(self, *, device: str, id: str, idempotency_key: str | None = None) -> Done:
        """Remove a bot and its conversations. The messages stay.

        device: The id of a device, or `default` for the only one there is.
        id: The id of the bot, from `bots.list`.
        """
        return self._gateway.call("DELETE", "/v1/devices/{device}/bots/{id}", locals())

    def end(self, *, device: str, chat: str, idempotency_key: str | None = None) -> Done:
        """End a conversation, and a pause with it. The next message starts a new one.

        device: The id of a device, or `default` for the only one there is.
        chat: Who gets a message: a phone number with country code, a username such as `@demo`, or the address of a group or channel.
        """
        return self._gateway.call("DELETE", "/v1/devices/{device}/bot-conversations/{chat}", locals())

    def get(self, *, device: str, id: str) -> Bot:
        """Read one bot.

        device: The id of a device, or `default` for the only one there is.
        id: The id of the bot, from `bots.list`.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/bots/{id}", locals())

    def list(self, *, device: str) -> List[Bot]:
        """List the bots of a device.

        device: The id of a device, or `default` for the only one there is.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/bots", locals())

    def models(self, *, device: str, service: Service, bot: str | None = UNSET, idempotency_key: str | None = None) -> List[str]:
        """List the models of OpenAI or a service that speaks like it, to choose one for a bot.

        device: The id of a device, or `default` for the only one there is.
        service: A service of the type `openai`. Its `model` may be left out.
        bot: Use the saved key of this bot, when you leave the key out.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/bots/models", locals())

    def pause(self, *, device: str, chat: str, minutes: int | None = UNSET, idempotency_key: str | None = None) -> Talk:
        """Make the bots of a device quiet in one chat, also in one where no bot talked yet.

        device: The id of a device, or `default` for the only one there is.
        chat: Who gets a message: a phone number with country code, a username such as `@demo`, or the address of a group or channel.
        minutes: How long. Until somebody resumes it when left out.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/bot-conversations/{chat}/pause", locals())

    def resume(self, *, device: str, chat: str, idempotency_key: str | None = None) -> Done:
        """Let the bot answer in a chat again, from where it was.

        device: The id of a device, or `default` for the only one there is.
        chat: Who gets a message: a phone number with country code, a username such as `@demo`, or the address of a group or channel.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/bot-conversations/{chat}/resume", locals())

    def start(self, *, device: str, id: str, chat: str, text: str | None = UNSET, variables: Dict[str, Any] = UNSET, idempotency_key: str | None = None) -> Talk:
        """Start a bot in a chat without waiting for a message there. It ends a pause and the conversation before.

        device: The id of a device, or `default` for the only one there is.
        id: The id of the bot, from `bots.list`.
        chat: Who gets a message: a phone number with country code, a username such as `@demo`, or the address of a group or channel.
        text: What the bot answers first, as if the person had written it. A flow that greets by itself needs none.
        variables: Your own values for this conversation, such as an order number.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/bots/{id}/start", locals())

    def test(self, *, device: str, id: str, text: str, anyway: bool = UNSET, changes: BotsTestChanges | None = UNSET, conversation: str | None = UNSET, variables: Dict[str, Any] = UNSET, idempotency_key: str | None = None) -> Tried2:
        """Ask a bot something and read its answer here. Nothing goes to WhatsApp.

        device: The id of a device, or `default` for the only one there is.
        id: The id of the bot, from `bots.list`.
        text: What the person writes.
        anyway: Ask also when the bot would leave this message alone because of its words or its hours.
        changes: Fields of the bot to try with other values, without saving them. The bot that answers people stays as it is.
        conversation: From the answer before, to go on with that conversation.
        variables: Your own values for this conversation.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/bots/{id}/test", locals())

    def update(self, *, device: str, id: str, chats: Literal["direct", "groups", "everywhere"] = UNSET, choices: Literal["list", "poll"] | Literal["numbers"] | Literal["buttons"] = UNSET, collect_seconds: int = UNSET, end_mark: str | None = UNSET, ends_after_minutes: int = UNSET, except_: List[str] = UNSET, gateway_url: str | None = UNSET, goodbye: str | None = UNSET, hours: BotsUpdateHours | None = UNSET, listen: BotsUpdateListen | None = UNSET, match: Literal["starts_with"] | Literal["contains"] | Literal["exact"] | Literal["pattern"] = UNSET, most_answers_per_hour: int = UNSET, name: str = UNSET, nudge: BotsUpdateNudge | None = UNSET, on_failure: str | None = UNSET, only: List[str] = UNSET, only_when_named: bool = UNSET, only_when_they_start: bool = UNSET, pause_words: List[str] = UNSET, paused: bool = UNSET, person_mark: str | None = UNSET, person_words: List[str] = UNSET, quiet_minutes_after_person: int = UNSET, reactions: bool = UNSET, restart_after_minutes: int = UNSET, resume_words: List[str] = UNSET, service: BotsUpdateServicePractice | BotsUpdateServiceHttp | BotsUpdateServiceN8n | BotsUpdateServiceTypebot | BotsUpdateServiceDify | BotsUpdateServiceFlowise | BotsUpdateServiceOpenai | BotsUpdateServiceLangflow | BotsUpdateServiceA2a | BotsUpdateServiceDialogflow | BotsUpdateServiceVoiceflow | BotsUpdateServiceBotpress | BotsUpdateServiceRasa | BotsUpdateServiceDirectLine = UNSET, split: bool = UNSET, stop_words: List[str] = UNSET, typing: bool = UNSET, typing_seconds: int = UNSET, variables: Dict[str, Any] = UNSET, words: List[str] = UNSET, idempotency_key: str | None = None) -> Bot:
        """Change a bot. Only the fields you send change, and a key you leave out stays.

        device: The id of a device, or `default` for the only one there is.
        chats: Where the bot answers: `direct` for chats with one person, `groups` or `everywhere`.
        choices: How the answers to pick from look in the chat.
        collect_seconds: Wait until the person wrote nothing for so many seconds, and give the bot everything at once. At most 60.
        end_mark: Words in an answer of the bot that end the conversation, such as `#end`. The person does not see them.
        ends_after_minutes: A conversation ends when nobody wrote for so many minutes. 1440 when left out, 0 means never.
        except_: Never these people and groups.
        gateway_url: Where the bot's program reaches this gateway, such as `https://whatsapp.example.com`. With it the bot gets links to the files people send. They work for a day and need no key.
        goodbye: Sent when a conversation ends by a word or by silence.
        hours: Opening hours on the clock of a place.
        listen: Turns voice messages into text before the bot gets them.
        match: `contains` one of the words, is `exact` one of them, `starts_with` one, or fits a `pattern`, a regular expression.
        most_answers_per_hour: More answers than this to one chat within an hour look like two robots that talk to each other, and the bot goes quiet there for an hour. 100 when left out, 0 means no limit.
        name: What you call the bot in lists. Customers do not see it.
        nudge: What happens when the person does not answer.
        on_failure: Sent when the bot cannot answer.
        only: Only these people and groups.
        only_when_named: In a group, answer only when somebody mentions this number or replies to it.
        only_when_they_start: Stay silent where your side wrote the first message of the last 24 hours.
        pause_words: When your side writes exactly one of these in a chat, the bot is quiet there until it is resumed.
        paused: The bot stays and answers nobody.
        person_mark: Words in an answer of the bot that call a person, such as `#person`. The person does not see them.
        person_words: Whoever writes exactly one of these gets a person. The bot is quiet from then on.
        quiet_minutes_after_person: So long the bot is quiet in a chat after a person of your side wrote there or was called. 60 when left out, 0 means it goes on at once, -1 means until it is resumed.
        reactions: Give emoji reactions to the bot too.
        restart_after_minutes: A new conversation starts no sooner than so many minutes after the last one ended.
        resume_words: When your side writes exactly one of these in a chat, the bot answers there again.
        service: The program that answers.
        split: Every paragraph becomes its own message.
        stop_words: Whoever writes exactly one of these ends the conversation.
        typing: Show "typing" while the bot thinks.
        typing_seconds: Show "typing" for so many seconds before each message of the answer. At most 30.
        variables: Your own values for the bot, next to what it knows about the person.
        words: Words that start it. Empty means every message. Bots with words come before bots without.
        """
        return self._gateway.call("PATCH", "/v1/devices/{device}/bots/{id}", locals())


class BusinessApi(Methods):
    def add_collection(self, *, device: str, name: str, products: List[str], idempotency_key: str | None = None) -> CollectionState:
        """Put products of this number together under one name.

        device: The id of a device, or `default` for the only one there is.
        name: At most 30 characters.
        products: The ids of the products.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/business/collections", locals())

    def add_product(self, *, device: str, name: str, pictures: List[Media], code: str | None = UNSET, currency: str | None = UNSET, description: str | None = UNSET, hidden: bool | None = UNSET, price: float | None = UNSET, sale_price: float | None = UNSET, url: str | None = UNSET, idempotency_key: str | None = None) -> Product:
        """Add a product to the catalog of this number. The first one makes the catalog too.

        device: The id of a device, or `default` for the only one there is.
        name: The name of the product, as customers see it.
        pictures: 1 to 10 pictures, the first one is the cover. WhatsApp takes no product without a picture.
        code: The number your business uses for it. No two products share one.
        currency: Three letters, such as `USD`. Needed with a price.
        description: The words under the product.
        hidden: Keep it in the catalog without showing it to anybody.
        price: Such as `12.5`. A product may go without a price.
        sale_price: The lower price, in the same units as `price`.
        url: Page of the product in your shop.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/business/products", locals())

    def change(self, *, device: str, address: str | None = UNSET, cart: bool | None = UNSET, categories: List[str] | None = UNSET, description: str | None = UNSET, email: str | None = UNSET, hours: List[NewOpening] | None = UNSET, hours_note: str | None = UNSET, latitude: float | None = UNSET, longitude: float | None = UNSET, timezone: str | None = UNSET, websites: List[str] | None = UNSET, idempotency_key: str | None = None) -> Done:
        """Change the business profile of this number. Only the fields you send change.

        device: The id of a device, or `default` for the only one there is.
        address: The street and town of the business.
        cart: Whether people can put products in a cart and order them.
        categories: The ids of what kind of business this is, as in `business.get`.
        description: What the business does, as its profile shows it.
        email: The mail address customers see.
        hours: When the business is open. An empty list takes the hours away.
        hours_note: A line below the hours, such as "Closed on holidays".
        latitude: Degrees north, below zero for south.
        longitude: Degrees east, below zero for west.
        timezone: The time zone of the hours, such as `Europe/London`.
        websites: The pages of the business.
        """
        return self._gateway.call("PATCH", "/v1/devices/{device}/business", locals())

    def change_collection(self, *, device: str, collection: str, add: List[str] = UNSET, name: str | None = UNSET, remove: List[str] = UNSET, idempotency_key: str | None = None) -> CollectionState:
        """Rename a collection of this number, or put products in and take them out.

        device: The id of a device, or `default` for the only one there is.
        collection: The id of the collection, from `business.collections`.
        add: Ids of products to put in.
        name: The name of the collection, as customers see it.
        remove: Ids of products to take out.
        """
        return self._gateway.call("PATCH", "/v1/devices/{device}/business/collections/{collection}", locals())

    def change_product(self, *, device: str, product: str, code: str | None = UNSET, currency: str | None = UNSET, description: str | None = UNSET, hidden: bool | None = UNSET, name: str | None = UNSET, pictures: List[BusinessChangeProductPicturesItem] | None = UNSET, price: float | None = UNSET, sale_price: float | None = UNSET, url: str | None = UNSET, idempotency_key: str | None = None) -> Product:
        """Change, hide or show a product of this number. Only the fields you send change.

        device: The id of a device, or `default` for the only one there is.
        product: The id of the product, from `business.products`.
        code: Your own number for the product. Customers can see it.
        currency: Three letters, such as `USD` or `EUR`.
        description: An empty text takes it away. The same goes for `url` and `code`.
        hidden: The product stays and customers do not see it.
        name: The new name of the product.
        pictures: Takes the place of all present pictures.
        price: 0 takes the price away.
        sale_price: 0 ends the sale.
        url: A page about the product.
        """
        return self._gateway.call("PATCH", "/v1/devices/{device}/business/products/{product}", locals())

    def collections(self, *, device: str, business: str, after: str | None = UNSET, limit: int | None = UNSET, products_limit: int | None = UNSET) -> Collections:
        """List the collections of a business with their products.

        device: The id of a device, or `default` for the only one there is.
        business: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        after: Where the next page begins, from the answer before.
        limit: 1 to 100, 20 when left out.
        products_limit: How many products of each collection, 1 to 500. 50 when left out.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/business/{business}/collections", locals())

    def delete_collection(self, *, device: str, collection: str, idempotency_key: str | None = None) -> Done:
        """Delete a collection of this number. Its products stay in the catalog.

        device: The id of a device, or `default` for the only one there is.
        collection: The id of the collection, from `business.collections`.
        """
        return self._gateway.call("DELETE", "/v1/devices/{device}/business/collections/{collection}", locals())

    def delete_product(self, *, device: str, product: str, idempotency_key: str | None = None) -> Done:
        """Delete a product from the catalog of this number.

        device: The id of a device, or `default` for the only one there is.
        product: The id of the product, from `business.products`.
        """
        return self._gateway.call("DELETE", "/v1/devices/{device}/business/products/{product}", locals())

    def get(self, *, device: str, business: str) -> Business:
        """Read the business profile of a contact or of this number.

        device: The id of a device, or `default` for the only one there is.
        business: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/business/{business}", locals())

    def order(self, *, device: str, business: str, order: str, token: str) -> Order:
        """Read what someone ordered. The order message holds the `order` id and the `token`.

        device: The id of a device, or `default` for the only one there is.
        business: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        order: The id of the order, from the message with it.
        token: The token of the order, from the same message.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/business/{business}/orders/{order}", locals())

    def products(self, *, device: str, business: str, after: str | None = UNSET, limit: int | None = UNSET) -> Products:
        """List the products a business sells on WhatsApp.

        device: The id of a device, or `default` for the only one there is.
        business: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        after: `next` of the previous page.
        limit: 1 to 100, 20 when left out.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/business/{business}/products", locals())

    def remove_cover(self, *, device: str, photo: str, idempotency_key: str | None = None) -> Done:
        """Remove the cover photo of the business profile, named by the id that WhatsApp gave it.

        device: The id of a device, or `default` for the only one there is.
        photo: The id that WhatsApp gave the photo.
        """
        return self._gateway.call("DELETE", "/v1/devices/{device}/business/cover/{photo}", locals())


class CallsApi(Methods):
    def answer(self, *, device: str, call: str, hang_up_after: bool = UNSET, play: CallsAnswerPlay | None = UNSET, record_with_consent: bool = UNSET, say: str | None = UNSET, sound: Literal["silence"] | Literal["tone"] | Literal["client"] = UNSET, video: bool = UNSET, voice: str | None = UNSET, idempotency_key: str | None = None) -> LiveCall:
        """Answer a call that is ringing.

        device: The id of a device, or `default` for the only one there is.
        call: The id of the call, from the event `call` or from `calls.start`.
        hang_up_after: Hang up when the file is over.
        play: A sound file to play, at most 10 minutes.
        record_with_consent: Record both sides. Set it only when everyone on the call agreed.
        say: Words to speak instead of a file. They need a speech server in the settings.
        sound: What the other side hears from the first second.
        video: Pictures need a client on both sockets, so `sound` must be `client`.
        voice: The voice for `say`, one of `speech.voices`.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/calls/{call}/answer", locals())

    def current(self, *, device: str) -> Current:
        """Read the call this device is in, or was in last.

        device: The id of a device, or `default` for the only one there is.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/calls/current", locals())

    def delete_recording(self, *, device: str, call: str, idempotency_key: str | None = None) -> Done:
        """Delete the recording of a call.

        device: The id of a device, or `default` for the only one there is.
        call: The id of the call, from the event `call` or from `calls.start`.
        """
        return self._gateway.call("DELETE", "/v1/devices/{device}/calls/{call}/recording", locals())

    def get(self, *, device: str, call: str) -> Call:
        """Read one call and how it ended.

        device: The id of a device, or `default` for the only one there is.
        call: The id of the call, from the event `call` or from `calls.start`.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/calls/{call}", locals())

    def hang_up(self, *, device: str, call: str, idempotency_key: str | None = None) -> Done:
        """End a call, or stop calling before it is answered.

        device: The id of a device, or `default` for the only one there is.
        call: The id of the call, from the event `call` or from `calls.start`.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/calls/{call}/hangup", locals())

    def link(self, *, device: str, video: bool = UNSET, idempotency_key: str | None = None) -> Link:
        """Make a link that starts a call for whoever opens it.

        device: The id of a device, or `default` for the only one there is.
        video: A link for calls with pictures.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/calls/link", locals())

    def list(self, *, device: str, chat: str | None = UNSET, direction: Literal["incoming", "outgoing", None] = UNSET, limit: int | None = UNSET, offset: int = UNSET) -> Calls:
        """List the calls this number got and made, newest first.

        device: The id of a device, or `default` for the only one there is.
        chat: Only calls from this person or in this group.
        direction: Only calls that came in, or only those that went out.
        limit: 1 to 500, 50 when left out.
        offset: How many to leave out from the beginning, for the next page.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/calls", locals())

    def mute(self, *, device: str, call: str, muted: bool, idempotency_key: str | None = None) -> LiveCall:
        """Mute or unmute your side of a call.

        device: The id of a device, or `default` for the only one there is.
        call: The id of the call, from the event `call` or from `calls.start`.
        muted: Whether the other side hears nothing from here.
        """
        return self._gateway.call("PUT", "/v1/devices/{device}/calls/{call}/mute", locals())

    def play(self, *, device: str, call: str, file: CallsPlayFile | None = UNSET, hang_up_after: bool = UNSET, say: str | None = UNSET, voice: str | None = UNSET, idempotency_key: str | None = None) -> LiveCall:
        """Play a sound file into a call, or speak words into it.

        device: The id of a device, or `default` for the only one there is.
        call: The id of the call, from the event `call` or from `calls.start`.
        file: At most 10 minutes. It plays instead of the microphone. Give this or `say`.
        hang_up_after: Hang up when the file is over.
        say: Words to speak instead of a file. They need a speech server in the settings.
        voice: The voice for `say`, one of `speech.voices`.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/calls/{call}/play", locals())

    def record(self, *, device: str, call: str, consent: bool, idempotency_key: str | None = None) -> LiveCall:
        """Record both sides of a call as a stereo WAV file, your side left.

        device: The id of a device, or `default` for the only one there is.
        call: The id of the call, from the event `call` or from `calls.start`.
        consent: True when everyone on the call agreed to the recording.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/calls/{call}/record", locals())

    def recording(self, *, device: str, call: str) -> HTTPResponse:
        """Download the recording of a call.

        device: The id of a device, or `default` for the only one there is.
        call: The id of the call, from the event `call` or from `calls.start`.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/calls/{call}/recording", locals(), file=True)

    def reject(self, *, device: str, call: str, idempotency_key: str | None = None) -> Call:
        """Decline a call that is ringing.

        device: The id of a device, or `default` for the only one there is.
        call: The id of the call, from the event `call` or from `calls.start`.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/calls/{call}/reject", locals())

    def start(self, *, device: str, to: Address, hang_up_after: bool = UNSET, play: Media | None = UNSET, record_with_consent: bool = UNSET, say: str | None = UNSET, sound: Sound = UNSET, video: bool = UNSET, voice: str | None = UNSET, idempotency_key: str | None = None) -> LiveCall:
        """Call someone. It can play a file or speak words and hang up, or carry the voice of a connected client.

        device: The id of a device, or `default` for the only one there is.
        hang_up_after: Hang up when the file is over.
        play: A sound file that plays once the call is answered, at most 10 minutes.
        record_with_consent: Record both sides from the answer on. Set it only when everyone on the call agreed.
        say: Words to speak once the call is answered, instead of a file. They need a speech server in the settings.
        video: Pictures need a client on both sockets, so `sound` must be `client`.
        voice: The voice for `say`, one of `speech.voices`.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/calls", locals())

    def stop_playing(self, *, device: str, call: str, idempotency_key: str | None = None) -> LiveCall:
        """Stop the file that plays in a call.

        device: The id of a device, or `default` for the only one there is.
        call: The id of the call, from the event `call` or from `calls.start`.
        """
        return self._gateway.call("DELETE", "/v1/devices/{device}/calls/{call}/play", locals())

    def stop_recording(self, *, device: str, call: str, idempotency_key: str | None = None) -> LiveCall:
        """Finish a recording and go on with the call.

        device: The id of a device, or `default` for the only one there is.
        call: The id of the call, from the event `call` or from `calls.start`.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/calls/{call}/record/stop", locals())

    def words(self, *, device: str, call: str, language: str | None = UNSET, idempotency_key: str | None = None) -> CallWords:
        """Write down what was said in a recorded call, each side for itself.

        device: The id of a device, or `default` for the only one there is.
        call: The id of the call, from the event `call` or from `calls.start`.
        language: The language that is spoken, such as `id`. Found by itself when left out.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/calls/{call}/words", locals())


class ChannelsApi(Methods):
    def admins(self, *, device: str, channel: str) -> ChannelTeam:
        """Read how many admins a channel has, and how this number shows itself as one of them.

        device: The id of a device, or `default` for the only one there is.
        channel: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/channels/{channel}/admins", locals())

    def become_admin(self, *, device: str, channel: str, idempotency_key: str | None = None) -> Done:
        """Accept an invitation to become an admin of a channel.

        device: The id of a device, or `default` for the only one there is.
        channel: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/channels/{channel}/admins/accept", locals())

    def countries(self) -> List[Country]:
        """List the countries that channels can be searched in."""
        return self._gateway.call("GET", "/v1/channels/countries", locals())

    def counts(self, *, device: str, channel: str, after: int, limit: int | None = UNSET, since: int | None = UNSET) -> List[ChannelMessage]:
        """Read how the views and reactions of a channel's messages changed.

        device: The id of a device, or `default` for the only one there is.
        channel: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        after: Only messages after this `server_id`.
        limit: 1 to 100, 50 when left out.
        since: Only changes since this time, in Unix seconds.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/channels/{channel}/counts", locals())

    def create(self, *, device: str, name: str, description: str | None = UNSET, idempotency_key: str | None = None) -> Channel:
        """Create a channel.

        device: The id of a device, or `default` for the only one there is.
        name: The name of the channel.
        description: What the channel is about.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/channels", locals())

    def delete(self, *, device: str, channel: str, idempotency_key: str | None = None) -> Done:
        """Delete a channel for everyone.

        device: The id of a device, or `default` for the only one there is.
        channel: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        """
        return self._gateway.call("DELETE", "/v1/devices/{device}/channels/{channel}", locals())

    def demote(self, *, device: str, channel: str, user: str, idempotency_key: str | None = None) -> Done:
        """Take the admin role from a person in a channel.

        device: The id of a device, or `default` for the only one there is.
        channel: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        user: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/channels/{channel}/admins/demote", locals())

    def directory(self, *, device: str, after: str | None = UNSET, categories: List[Literal["business", "entertainment", "lifestyle", "news", "organizations", "people", "sports"]] = UNSET, countries: List[str] = UNSET, limit: int | None = UNSET, query: str | None = UNSET, view: Literal["recommended", "trending", "popular", "new", "featured"] = UNSET) -> Directory:
        """Find public channels by words, or browse them.

        device: The id of a device, or `default` for the only one there is.
        after: `next` of the previous page.
        categories: Only channels about these things.
        countries: Two letters each, such as ID or US. Only for browsing.
        limit: 1 to 100, 50 when left out.
        query: Words to search for. Without them the channels of `view` are listed.
        view: Which public channels to show.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/channels/directory", locals())

    def file(self, *, device: str, channel: str, server_id: int) -> HTTPResponse:
        """Download the file of a message in a channel.

        device: The id of a device, or `default` for the only one there is.
        channel: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        server_id: The number of the post in its channel, from `channels.messages`.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/channels/{channel}/messages/{server_id}/file", locals(), file=True)

    def follow(self, *, device: str, channel: str, idempotency_key: str | None = None) -> Channel:
        """Follow a channel.

        device: The id of a device, or `default` for the only one there is.
        channel: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/channels/{channel}/follow", locals())

    def followers(self, *, device: str, channel: str, limit: int | None = UNSET) -> List[Follower]:
        """List the followers of a channel this number runs.

        device: The id of a device, or `default` for the only one there is.
        channel: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        limit: 1 to 1000, 100 when left out.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/channels/{channel}/followers", locals())

    def get(self, *, device: str, channel: str) -> Channel:
        """Read one channel.

        device: The id of a device, or `default` for the only one there is.
        channel: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/channels/{channel}", locals())

    def invite_admin(self, *, device: str, channel: str, user: str, idempotency_key: str | None = None) -> AdminInvite:
        """Allow a person to become an admin of a channel. Send them the answer with `messages.send_channel_admin_invite`.

        device: The id of a device, or `default` for the only one there is.
        channel: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        user: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/channels/{channel}/admins/invites", locals())

    def list(self, *, device: str) -> List[Channel]:
        """List the channels this number follows or owns.

        device: The id of a device, or `default` for the only one there is.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/channels", locals())

    def live(self, *, device: str, channel: str, idempotency_key: str | None = None) -> LiveChannel:
        """Follow the views and reactions of a channel live, until you stop it.

        device: The id of a device, or `default` for the only one there is.
        channel: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/channels/{channel}/live", locals())

    def live_list(self, *, device: str) -> List[LiveChannel]:
        """List the channels that are followed live.

        device: The id of a device, or `default` for the only one there is.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/live-channels", locals())

    def live_stop(self, *, device: str, channel: str, idempotency_key: str | None = None) -> Done:
        """Stop following a channel live.

        device: The id of a device, or `default` for the only one there is.
        channel: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        """
        return self._gateway.call("DELETE", "/v1/devices/{device}/channels/{channel}/live", locals())

    def messages(self, *, device: str, channel: str, before: int | None = UNSET, limit: int | None = UNSET) -> List[ChannelMessage]:
        """Read the messages of a channel, newest first.

        device: The id of a device, or `default` for the only one there is.
        channel: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        before: Only messages before this `server_id`.
        limit: 1 to 100, 50 when left out.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/channels/{channel}/messages", locals())

    def mute(self, *, device: str, channel: str, idempotency_key: str | None = None) -> Done:
        """Turn notifications of a channel off.

        device: The id of a device, or `default` for the only one there is.
        channel: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/channels/{channel}/mute", locals())

    def preview(self, *, device: str, invite: str) -> Channel:
        """Look at a channel behind a link without following it.

        device: The id of a device, or `default` for the only one there is.
        invite: The link of the channel, or the code at its end.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/channels/preview", locals())

    def react(self, *, device: str, channel: str, server_id: int, emoji: str = UNSET, idempotency_key: str | None = None) -> Done:
        """React to a message in a channel. An empty emoji takes the reaction back.

        device: The id of a device, or `default` for the only one there is.
        channel: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        server_id: The number of the post in its channel, from `channels.messages`.
        emoji: One emoji. Empty takes your reaction back.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/channels/{channel}/messages/{server_id}/reaction", locals())

    def remove_picture(self, *, device: str, channel: str, idempotency_key: str | None = None) -> Channel:
        """Remove the picture of a channel.

        device: The id of a device, or `default` for the only one there is.
        channel: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        """
        return self._gateway.call("DELETE", "/v1/devices/{device}/channels/{channel}/picture", locals())

    def seen(self, *, device: str, channel: str, posts: List[int], idempotency_key: str | None = None) -> Done:
        """Count posts of a channel as seen by this number.

        device: The id of a device, or `default` for the only one there is.
        channel: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        posts: The `server_id` of each post.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/channels/{channel}/seen", locals())

    def set_picture(self, *, device: str, channel: str, picture: ChannelsSetPicturePicture, idempotency_key: str | None = None) -> Channel:
        """Change the picture of a channel.

        device: The id of a device, or `default` for the only one there is.
        channel: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        picture: A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself.
        """
        return self._gateway.call("PUT", "/v1/devices/{device}/channels/{channel}/picture", locals())

    def transfer(self, *, device: str, channel: str, user: str, idempotency_key: str | None = None) -> Done:
        """Give a channel to one of its admins.

        device: The id of a device, or `default` for the only one there is.
        channel: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        user: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/channels/{channel}/owner", locals())

    def unfollow(self, *, device: str, channel: str, idempotency_key: str | None = None) -> Done:
        """Stop following a channel.

        device: The id of a device, or `default` for the only one there is.
        channel: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        """
        return self._gateway.call("DELETE", "/v1/devices/{device}/channels/{channel}/follow", locals())

    def uninvite_admin(self, *, device: str, channel: str, user: str, idempotency_key: str | None = None) -> Done:
        """Take back such an invitation.

        device: The id of a device, or `default` for the only one there is.
        channel: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        user: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        """
        return self._gateway.call("DELETE", "/v1/devices/{device}/channels/{channel}/admins/invites/{user}", locals())

    def unmute(self, *, device: str, channel: str, idempotency_key: str | None = None) -> Done:
        """Turn notifications of a channel on.

        device: The id of a device, or `default` for the only one there is.
        channel: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        """
        return self._gateway.call("DELETE", "/v1/devices/{device}/channels/{channel}/mute", locals())

    def update(self, *, device: str, channel: str, description: str | None = UNSET, name: str | None = UNSET, idempotency_key: str | None = None) -> Channel:
        """Change the name or description of a channel.

        device: The id of a device, or `default` for the only one there is.
        channel: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        description: What the channel is about.
        name: The name of the channel.
        """
        return self._gateway.call("PATCH", "/v1/devices/{device}/channels/{channel}", locals())


class ChatsApi(Methods):
    def archive(self, *, device: str, chat: str, idempotency_key: str | None = None) -> Done:
        """Archive a chat.

        device: The id of a device, or `default` for the only one there is.
        chat: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/chats/{chat}/archive", locals())

    def change_all(self, *, device: str, change: ToAll, after: str | None = UNSET, before: int | None = UNSET, keep_starred: bool = UNSET, kind: str | None = UNSET, idempotency_key: str | None = None) -> AllChanged:
        """Archive, clear, delete or mark as read all chats, or those that fit. One call works for at most 20 seconds, and `next` says where the next one goes on.

        device: The id of a device, or `default` for the only one there is.
        change: What happens to each chat. `clear` and `delete` count on all devices of this number and cannot be undone.
        after: The `next` of the answer before.
        before: Only chats whose newest message is older than this, in unix seconds.
        keep_starred: Keep the messages with a star. Only for `clear`.
        kind: Only `person` or `group` chats. All when left out.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/chats/all", locals())

    def clear(self, *, device: str, chat: str, keep_media: bool = UNSET, keep_starred: bool = UNSET, idempotency_key: str | None = None) -> Done:
        """Remove the messages of a chat on all devices of this number.

        device: The id of a device, or `default` for the only one there is.
        chat: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        keep_media: The files stay on the phone. Only the messages go.
        keep_starred: Starred messages stay.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/chats/{chat}/clear", locals())

    def delete(self, *, device: str, chat: str, keep_media: bool = UNSET, idempotency_key: str | None = None) -> Done:
        """Delete a chat on all devices of this number.

        device: The id of a device, or `default` for the only one there is.
        chat: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        keep_media: The files stay on the phone. Only the messages go.
        """
        return self._gateway.call("DELETE", "/v1/devices/{device}/chats/{chat}", locals())

    def disappearing(self, *, device: str, chat: str, seconds: int, idempotency_key: str | None = None) -> Done:
        """Set how long messages in a chat stay. 0 keeps them.

        device: The id of a device, or `default` for the only one there is.
        chat: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        seconds: How long new messages stay, such as 86400 for a day. 0 turns it off.
        """
        return self._gateway.call("PUT", "/v1/devices/{device}/chats/{chat}/disappearing", locals())

    def get(self, *, device: str, chat: str) -> Chat:
        """Read one chat.

        device: The id of a device, or `default` for the only one there is.
        chat: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/chats/{chat}", locals())

    def list(self, *, device: str, archived: bool | None = UNSET, kind: Literal["person", "group", "channel"] | Literal["list"] | None = UNSET, label: str | None = UNSET, limit: int | None = UNSET, muted: bool | None = UNSET, offset: int = UNSET, pictures: bool = UNSET, pinned: bool | None = UNSET, query: str | None = UNSET, unanswered: bool = UNSET, unread: bool = UNSET, with_files: bool = UNSET) -> Chats:
        """List the chats with their newest message and the number of unread ones.

        device: The id of a device, or `default` for the only one there is.
        archived: Only archived chats, or only chats that are not archived. All chats when left out.
        kind: Only chats with a person, only groups or only channels.
        label: Only chats with this label, by its id or its name.
        limit: 1 to 500, 50 when left out.
        muted: Only muted chats, or only chats that make a sound.
        offset: How many to leave out from the beginning, for the next page.
        pictures: Also give the address of the picture of each chat. One that is not known yet is there the next time.
        pinned: Only pinned chats, or only chats that are not pinned.
        query: Part of the name or the number.
        unanswered: Only chats with a person who wrote last. An answer from the phone, a bot or your program counts, a blast does not.
        unread: Only chats with unread messages.
        with_files: Only chats with pictures, videos, sounds, documents or stickers.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/chats", locals())

    def load_history(self, *, device: str, chat: str, count: int | None = UNSET, idempotency_key: str | None = None) -> Done:
        """Ask the phone for older messages of a chat. They arrive within seconds, with a `history.received` event.

        device: The id of a device, or `default` for the only one there is.
        chat: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        count: How many older messages to ask for, 1 to 500. 50 when left out.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/chats/{chat}/history", locals())

    def lock(self, *, device: str, chat: str, idempotency_key: str | None = None) -> Done:
        """Move a chat to the locked chats.

        device: The id of a device, or `default` for the only one there is.
        chat: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/chats/{chat}/lock", locals())

    def mute(self, *, device: str, chat: str, seconds: int | None = UNSET, idempotency_key: str | None = None) -> Done:
        """Mute a chat, for ever or for a number of seconds.

        device: The id of a device, or `default` for the only one there is.
        chat: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        seconds: How long. Without it the chat stays muted until you change it.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/chats/{chat}/mute", locals())

    def pin(self, *, device: str, chat: str, idempotency_key: str | None = None) -> Done:
        """Pin a chat to the top.

        device: The id of a device, or `default` for the only one there is.
        chat: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/chats/{chat}/pin", locals())

    def read(self, *, device: str, chat: str, idempotency_key: str | None = None) -> Done:
        """Mark a chat as read. Read receipts are a separate operation, `messages.read`.

        device: The id of a device, or `default` for the only one there is.
        chat: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        """
        return self._gateway.call("DELETE", "/v1/devices/{device}/chats/{chat}/unread", locals())

    def typing(self, *, device: str, chat: str, state: Literal["typing", "recording", "stopped"], seconds: int | None = UNSET, idempotency_key: str | None = None) -> Done:
        """Show that this number is typing or recording in a chat.

        device: The id of a device, or `default` for the only one there is.
        chat: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        state: What the other side sees: `typing`, `recording` or `stopped`.
        seconds: Keep showing it this long, at most 600. The next message to this chat, or `stopped`, ends it. Without this WhatsApp takes it away after some twenty seconds.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/chats/{chat}/typing", locals())

    def unarchive(self, *, device: str, chat: str, idempotency_key: str | None = None) -> Done:
        """Take a chat out of the archive.

        device: The id of a device, or `default` for the only one there is.
        chat: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        """
        return self._gateway.call("DELETE", "/v1/devices/{device}/chats/{chat}/archive", locals())

    def unlock(self, *, device: str, chat: str, idempotency_key: str | None = None) -> Done:
        """Take a chat out of the locked chats.

        device: The id of a device, or `default` for the only one there is.
        chat: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        """
        return self._gateway.call("DELETE", "/v1/devices/{device}/chats/{chat}/lock", locals())

    def unmute(self, *, device: str, chat: str, idempotency_key: str | None = None) -> Done:
        """Unmute a chat.

        device: The id of a device, or `default` for the only one there is.
        chat: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        """
        return self._gateway.call("DELETE", "/v1/devices/{device}/chats/{chat}/mute", locals())

    def unpin(self, *, device: str, chat: str, idempotency_key: str | None = None) -> Done:
        """Unpin a chat.

        device: The id of a device, or `default` for the only one there is.
        chat: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        """
        return self._gateway.call("DELETE", "/v1/devices/{device}/chats/{chat}/pin", locals())

    def unread(self, *, device: str, chat: str, idempotency_key: str | None = None) -> Done:
        """Mark a chat as unread.

        device: The id of a device, or `default` for the only one there is.
        chat: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/chats/{chat}/unread", locals())


class ChatwootApi(Methods):
    def bring_history(self, *, device: str, days: int | None = UNSET, skip_files: bool = UNSET, skip_groups: bool = UNSET, timezone: str | None = UNSET, idempotency_key: str | None = None) -> Progress:
        """Bring the messages of the last days to Chatwoot. Messages that are there already are left alone. It goes on after the answer.

        device: The id of a device, or `default` for the only one there is.
        days: 1 to 365, 3 when left out.
        skip_files: Leave pictures, videos, sounds and documents out. Their names are written instead.
        skip_groups: Groups stay out of Chatwoot.
        timezone: Whose clock tells the days apart, such as `Europe/London`. UTC when left out.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/chatwoot/history", locals())

    def connect(self, *, device: str, account_id: int = UNSET, api_messages: bool = UNSET, gateway: str | None = UNSET, inbox_id: int | None = UNSET, inbox_name: str | None = UNSET, keep_deleted: bool = UNSET, keep_unread: bool = UNSET, language: Language = UNSET, link_page: bool = UNSET, new_conversation: bool = UNSET, no_previews: bool = UNSET, paused: bool = UNSET, pending: bool = UNSET, phone_as_note: bool = UNSET, secret: str | None = UNSET, sign: bool = UNSET, skip_chats: List[Address] = UNSET, skip_groups: bool = UNSET, take_over: bool = UNSET, token: str | None = UNSET, url: str = UNSET, idempotency_key: str | None = None) -> Connection:
        """Connect a device to Chatwoot, or change the connection. Give url, account_id, token and gateway, and an inbox is made. Only the fields you send change. A new url clears the token.

        device: The id of a device, or `default` for the only one there is.
        account_id: The number in the address of Chatwoot, after `/accounts/`.
        api_messages: Also show what your programs send over the API. Each person they write to gets a conversation.
        gateway: Where Chatwoot reaches this gateway, such as `https://whatsapp.example.com`.
        inbox_id: The inbox to use. Left out, one is made.
        inbox_name: The name of an inbox that is made.
        keep_deleted: Leave a message on WhatsApp when an agent deletes it in Chatwoot.
        keep_unread: Leave a chat unread on WhatsApp when an agent answers it.
        language: The language of what the gateway itself writes to the agents: `en`, `id`, `pt` or `es`.
        link_page: When the number is no longer linked, tell the agent who answers a link that links it again. Whoever reads that conversation in Chatwoot can use it, once. The browser of an agent has to reach `gateway` for it.
        new_conversation: Start a new conversation when the last one is resolved. Otherwise that one opens again.
        no_previews: Send links without a preview.
        paused: Nothing goes to Chatwoot or comes from it until you turn this off.
        pending: New conversations wait as pending, for a bot to look at them first.
        phone_as_note: Show what is written on the phone as a private note, and not as an answer.
        secret: Proves that a request comes from Chatwoot. Taken from the inbox when you leave it out. Never shown again.
        sign: Write the name of the agent above each answer.
        skip_chats: Chats that stay out of Chatwoot.
        skip_groups: Groups stay out of Chatwoot.
        take_over: Point the inbox here, also when it sends its messages to another address now.
        token: The access token of an administrator, from the profile settings of Chatwoot. Never shown again.
        url: Where Chatwoot is, such as `https://chat.example.com`.
        """
        return self._gateway.call("PATCH", "/v1/devices/{device}/chatwoot", locals())

    def disconnect(self, *, device: str, idempotency_key: str | None = None) -> Done:
        """Disconnect a device from Chatwoot. The inbox and its conversations stay there.

        device: The id of a device, or `default` for the only one there is.
        """
        return self._gateway.call("DELETE", "/v1/devices/{device}/chatwoot", locals())

    def get(self, *, device: str) -> Connection:
        """Read how a device is connected to Chatwoot.

        device: The id of a device, or `default` for the only one there is.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/chatwoot", locals())

    def history(self, *, device: str) -> Progress:
        """Read how far the messages from before are.

        device: The id of a device, or `default` for the only one there is.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/chatwoot/history", locals())

    def list(self) -> List[Connection]:
        """List the devices that are connected to Chatwoot."""
        return self._gateway.call("GET", "/v1/chatwoot", locals())


class CloudApi(Methods):
    def analytics(self, *, device: str, about: Literal["messages"] | Literal["conversations"] | Literal["pricing"] | Literal["templates"], end: int, start: int, granularity: str | None = UNSET, templates: List[str] = UNSET) -> Any:
        """Read what Meta counted for the official account: messages, conversations, costs or templates.

        device: The id of a device, or `default` for the only one there is.
        about: What to count: messages, conversations or templates.
        end: Unix time in seconds.
        start: Unix time in seconds.
        granularity: `DAY` when left out. Messages also know `HALF_HOUR` and `MONTH`, the others `HALF_HOUR`, `DAILY` and `MONTHLY`.
        templates: Meta's ids of the templates to count, at most 10.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/cloud/analytics", locals())

    def change_flow(self, *, device: str, flow: str, categories: List[str] | None = UNSET, endpoint_uri: str | None = UNSET, name: str | None = UNSET, idempotency_key: str | None = None) -> Done:
        """Change the name, the categories or the endpoint of a form.

        device: The id of a device, or `default` for the only one there is.
        flow: Meta's id of the flow, from `cloud.flows`.
        categories: The new kinds of the flow, such as `SIGN_UP` or `SURVEY`.
        endpoint_uri: Where phones ask for the next screen.
        name: The new name of the flow.
        """
        return self._gateway.call("PATCH", "/v1/devices/{device}/cloud/flows/{flow}", locals())

    def change_qr_code(self, *, device: str, code: str, text: str, idempotency_key: str | None = None) -> CloudQrCode:
        """Change the text behind a QR code. What is printed already goes on working.

        device: The id of a device, or `default` for the only one there is.
        code: The code, from `cloud.qr_codes`.
        text: The new text. The printed code goes on working.
        """
        return self._gateway.call("PATCH", "/v1/devices/{device}/cloud/qr-codes/{code}", locals())

    def change_shop(self, *, device: str, is_cart_enabled: bool | None = UNSET, is_catalog_visible: bool | None = UNSET, idempotency_key: str | None = None) -> Done:
        """Show or hide the catalog and the cart of an official number.

        device: The id of a device, or `default` for the only one there is.
        is_cart_enabled: People can put products into a cart.
        is_catalog_visible: People see the catalog on the profile.
        """
        return self._gateway.call("PATCH", "/v1/devices/{device}/cloud/shop", locals())

    def change_template(self, *, device: str, template: str, category: str | None = UNSET, components: List[Any] | None = UNSET, idempotency_key: str | None = None) -> Done:
        """Change a message template at Meta. It has to be approved again.

        device: The id of a device, or `default` for the only one there is.
        template: Meta's id of the template, from `cloud.templates`.
        category: `MARKETING`, `UTILITY` or `AUTHENTICATION`.
        components: All its parts, also those that stay the same.
        """
        return self._gateway.call("PATCH", "/v1/devices/{device}/cloud/templates/{template}", locals())

    def connect(self, *, device: str, account_id: str, app_secret: str, phone_number_id: str, token: str, catalog_id: str | None = UNSET, gateway: str | None = UNSET, server: str | None = UNSET, version: str | None = UNSET, idempotency_key: str | None = None) -> CloudAccount:
        """Put a device on the official WhatsApp API of Meta in place of a linked phone. Sending, webhooks, bots and Chatwoot stay the same.

        device: The id of a device, or `default` for the only one there is.
        account_id: The id of the WhatsApp Business account that the number belongs to.
        app_secret: The secret of your app at Meta. It proves that a webhook really comes from Meta.
        phone_number_id: Meta's id of the phone number, a long number that is not the phone number itself.
        token: The access token of a system user, with the rights `whatsapp_business_messaging` and `whatsapp_business_management`. Nothing shows it again.
        catalog_id: The id of the catalog whose products this number shows.
        gateway: Where Meta reaches this gateway, such as `https://whatsapp.example.com`. With it, WavePost points the webhook of the number here by itself, and you change nothing in Meta's dashboard.
        server: Another address for Meta's API, for a proxy of your own or for tests.
        version: The version of Meta's API, such as `v27.0`. The newest one that this WavePost knows when left out.
        """
        return self._gateway.call("PUT", "/v1/devices/{device}/cloud", locals())

    def copy_flows(self, *, device: str, from_account: str, names: List[str] = UNSET, idempotency_key: str | None = None) -> Any:
        """Copy forms from another official account of the same business into this one.

        device: The id of a device, or `default` for the only one there is.
        from_account: The account that has them now.
        names: The names of the flows. All of them when left out.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/cloud/flows/copy", locals())

    def create_flow(self, *, device: str, categories: List[str], name: str, copy_of: str | None = UNSET, endpoint_uri: str | None = UNSET, json: Any = UNSET, publish: bool = UNSET, idempotency_key: str | None = None) -> CloudMade:
        """Make a new form, empty, with its screens, or as a copy of another one.

        device: The id of a device, or `default` for the only one there is.
        categories: Such as `SIGN_UP`, `APPOINTMENT_BOOKING`, `CONTACT_US`, `SURVEY` or `OTHER`.
        name: What you call the flow. Customers do not see it.
        copy_of: Begin with a copy of this flow.
        endpoint_uri: Where phones ask for the next screen. `cloud.flow_endpoint` shows the address of WavePost for it.
        json: Its screens, in Meta's Flow JSON. They can come later, with `cloud.set_flow_json`.
        publish: Publish it at once. Its screens have to be free of errors for that.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/cloud/flows", locals())

    def create_qr_code(self, *, device: str, text: str, picture: str | None = UNSET, idempotency_key: str | None = None) -> CloudQrCode:
        """Make a QR code and a link that open a chat with an official number, with a text already written.

        device: The id of a device, or `default` for the only one there is.
        text: What stands in the chat before the person sends it.
        picture: Also give a picture: `PNG` or `SVG`. `PNG` when left out.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/cloud/qr-codes", locals())

    def create_template(self, *, device: str, category: str, components: List[Any], language: str, name: str, allow_category_change: bool = UNSET, parameter_format: str | None = UNSET, idempotency_key: str | None = None) -> CloudMade:
        """Hand a new message template to Meta for approval. The event `cloud.news` tells the outcome.

        device: The id of a device, or `default` for the only one there is.
        category: `MARKETING`, `UTILITY` or `AUTHENTICATION`.
        components: Its parts, in Meta's own form: `[{"type": "BODY", "text": "Hi {{1}}", "example": {"body_text": [["Ben"]]}}]`.
        language: Such as `id` or `en_US`.
        name: Small letters, digits and `_`.
        allow_category_change: Let Meta put it into another category in place of refusing it.
        parameter_format: `NAMED` when the fields have names, such as `{{order}}`. Numbers, such as `{{1}}`, when left out.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/cloud/templates", locals())

    def delete_flow(self, *, device: str, flow: str, idempotency_key: str | None = None) -> Done:
        """Delete a form that was never published.

        device: The id of a device, or `default` for the only one there is.
        flow: Meta's id of the flow, from `cloud.flows`.
        """
        return self._gateway.call("DELETE", "/v1/devices/{device}/cloud/flows/{flow}", locals())

    def delete_media(self, *, device: str, media: str, idempotency_key: str | None = None) -> Done:
        """Delete a file at Meta before its 30 days are over.

        device: The id of a device, or `default` for the only one there is.
        media: Meta's id of the file.
        """
        return self._gateway.call("DELETE", "/v1/devices/{device}/cloud/media/{media}", locals())

    def delete_qr_code(self, *, device: str, code: str, idempotency_key: str | None = None) -> Done:
        """Delete a QR code of an official number. The printed code stops working.

        device: The id of a device, or `default` for the only one there is.
        code: The code, from `cloud.qr_codes`.
        """
        return self._gateway.call("DELETE", "/v1/devices/{device}/cloud/qr-codes/{code}", locals())

    def delete_template(self, *, device: str, name: str, template: str | None = UNSET, idempotency_key: str | None = None) -> Done:
        """Delete a message template at Meta, in one language or in all.

        device: The id of a device, or `default` for the only one there is.
        name: The name of the template. It goes in every language, unless you name one with `template`.
        template: Meta's id of the one language to delete.
        """
        return self._gateway.call("DELETE", "/v1/devices/{device}/cloud/templates", locals())

    def deregister(self, *, device: str, idempotency_key: str | None = None) -> Done:
        """Take the number off the official API at Meta, to use it in the WhatsApp app again.

        device: The id of a device, or `default` for the only one there is.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/cloud/deregister", locals())

    def disconnect(self, *, device: str, idempotency_key: str | None = None) -> Done:
        """Take a device off the official API. Its chats stay, and it can be linked to a phone afterwards.

        device: The id of a device, or `default` for the only one there is.
        """
        return self._gateway.call("DELETE", "/v1/devices/{device}/cloud", locals())

    def flow(self, *, device: str, flow: str) -> CloudFlow:
        """Read one form, what is wrong with it, and a link that shows it in a browser.

        device: The id of a device, or `default` for the only one there is.
        flow: Meta's id of the flow, from `cloud.flows`.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/cloud/flows/{flow}", locals())

    def flow_endpoint(self, *, device: str) -> FlowEndpoint:
        """Read the address where phones ask for the next screen of a form, and whether Meta has the key for it.

        device: The id of a device, or `default` for the only one there is.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/cloud/flow-endpoint", locals())

    def flow_json(self, *, device: str, flow: str) -> Any:
        """Read the screens of a form, in Meta's Flow JSON.

        device: The id of a device, or `default` for the only one there is.
        flow: Meta's id of the flow, from `cloud.flows`.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/cloud/flows/{flow}/json", locals())

    def flow_metrics(self, *, device: str, flow: str, metric: Literal["request_count", "request_error", "request_error_rate", "request_latency_seconds_ceil"] | Literal["availability"], since: str, until: str, granularity: str | None = UNSET) -> Any:
        """Read how the endpoint of a form does: requests, errors and how long an answer takes.

        device: The id of a device, or `default` for the only one there is.
        flow: Meta's id of the flow, from `cloud.flows`.
        metric: Which figure to read.
        since: The first day, as `2026-12-01`.
        until: The last day, as `2026-12-31`.
        granularity: `DAY` when left out, or `HOUR` or `LIFETIME`.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/cloud/flows/{flow}/metrics", locals())

    def flows(self, *, device: str, after: str | None = UNSET, limit: int | None = UNSET) -> CloudFlowPage:
        """List the forms (WhatsApp Flows) of the official account.

        device: The id of a device, or `default` for the only one there is.
        after: Goes on after an earlier page.
        limit: At most this many, 100 when left out.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/cloud/flows", locals())

    def get(self, *, device: str) -> CloudAccount:
        """Read the official account of a device: the number as Meta sees it, its quality, and what is still to be done.

        device: The id of a device, or `default` for the only one there is.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/cloud", locals())

    def graph(self, *, device: str, method: GraphVerb, path: str, body: Any = UNSET, query: Dict[str, str] = UNSET, idempotency_key: str | None = None) -> Any:
        """Ask Meta's API anything else with the token of a device: users, credit lines, business details, and what is new there.

        device: The id of a device, or `default` for the only one there is.
        method: The verb of the request.
        path: The path below the version. `{number}`, `{account}` and `{catalog}` stand for the ids of this device, as in `{account}/assigned_users`.
        body: The JSON to send.
        query: What stands behind the question mark.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/cloud/graph", locals())

    def media(self, *, device: str, media: str) -> CloudMedia:
        """Read what Meta knows about a file it keeps.

        device: The id of a device, or `default` for the only one there is.
        media: Meta's id of the file.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/cloud/media/{media}", locals())

    def media_file(self, *, device: str, media: str) -> HTTPResponse:
        """Download a file that Meta keeps. The files of messages are here already.

        device: The id of a device, or `default` for the only one there is.
        media: Meta's id of the file.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/cloud/media/{media}/file", locals(), file=True)

    def numbers(self, *, device: str, after: str | None = UNSET, limit: int | None = UNSET) -> CloudNumberPage:
        """List all phone numbers of the official account.

        device: The id of a device, or `default` for the only one there is.
        after: Goes on after an earlier page.
        limit: At most this many, 100 when left out.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/cloud/numbers", locals())

    def publish_flow(self, *, device: str, flow: str, idempotency_key: str | None = None) -> Done:
        """Publish a form, so that it can be sent. Its screens cannot be changed afterwards.

        device: The id of a device, or `default` for the only one there is.
        flow: Meta's id of the flow, from `cloud.flows`.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/cloud/flows/{flow}/publish", locals())

    def qr_code(self, *, device: str, code: str) -> CloudQrCode:
        """Read one QR code of an official number.

        device: The id of a device, or `default` for the only one there is.
        code: The code, from `cloud.qr_codes`.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/cloud/qr-codes/{code}", locals())

    def qr_codes(self, *, device: str, after: str | None = UNSET, limit: int | None = UNSET) -> CloudQrCodePage:
        """List the QR codes of an official number that open a chat with a text already written.

        device: The id of a device, or `default` for the only one there is.
        after: Goes on after an earlier page.
        limit: At most this many, 100 when left out.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/cloud/qr-codes", locals())

    def register(self, *, device: str, pin: str, idempotency_key: str | None = None) -> Done:
        """Register the number for the official API, or once more after it was moved. Without this, it cannot send.

        device: The id of a device, or `default` for the only one there is.
        pin: 6 digits. Meta asks for them whenever this number is registered again.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/cloud/register", locals())

    def request_code(self, *, device: str, by: CodeBy, language: str, idempotency_key: str | None = None) -> Done:
        """Let Meta send a code to the number, by SMS or by voice, to prove that it is yours.

        device: The id of a device, or `default` for the only one there is.
        by: Whether the code comes by SMS or in a call.
        language: The language of the message or the voice, such as `id` or `en_US`.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/cloud/request-code", locals())

    def retire_flow(self, *, device: str, flow: str, idempotency_key: str | None = None) -> Done:
        """Retire a published form for good. Forms that were sent already cannot be opened any more.

        device: The id of a device, or `default` for the only one there is.
        flow: Meta's id of the flow, from `cloud.flows`.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/cloud/flows/{flow}/retire", locals())

    def set_flow_endpoint(self, *, device: str, forward_url: str | None = UNSET, private_key: str | None = UNSET, idempotency_key: str | None = None) -> FlowEndpoint:
        """Let WavePost open the sealed questions of forms and ask your own address for the next screen. It makes the key and gives it to Meta.

        device: The id of a device, or `default` for the only one there is.
        forward_url: Your address that says which screen comes next. It gets what the person filled in as JSON, and answers with `{"screen": "...", "data": {...}}`. Without it, this only answers Meta's checks.
        private_key: Your own RSA key of 2048 bits or more, as `openssl genpkey` writes it. One is made here when left out, and then it never leaves this server.
        """
        return self._gateway.call("PUT", "/v1/devices/{device}/cloud/flow-endpoint", locals())

    def set_flow_json(self, *, device: str, flow: str, json: Any, idempotency_key: str | None = None) -> CloudMade:
        """Replace the screens of a form that is not published. The answer lists what is wrong with them.

        device: The id of a device, or `default` for the only one there is.
        flow: Meta's id of the flow, from `cloud.flows`.
        json: All its screens, in Meta's Flow JSON.
        """
        return self._gateway.call("PUT", "/v1/devices/{device}/cloud/flows/{flow}/json", locals())

    def set_pin(self, *, device: str, pin: str, idempotency_key: str | None = None) -> Done:
        """Set the PIN that Meta asks for when this number is registered again.

        device: The id of a device, or `default` for the only one there is.
        pin: 6 digits. Meta asks for them whenever this number is registered again.
        """
        return self._gateway.call("PUT", "/v1/devices/{device}/cloud/pin", locals())

    def shop(self, *, device: str) -> CloudShop:
        """Read whether people see the catalog and the cart of an official number.

        device: The id of a device, or `default` for the only one there is.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/cloud/shop", locals())

    def sign_up(self, *, app_id: str, app_secret: str, code: str, server: str | None = UNSET, idempotency_key: str | None = None) -> CloudToken:
        """Turn the code of Meta's sign-up window (Embedded Signup) into a token for `cloud.connect`.

        app_id: The id of your app at Meta.
        app_secret: The secret of your app at Meta.
        code: The code that the sign-up window of Meta gave to your page. It works for 30 seconds.
        server: Another address for Meta's API, for a proxy of your own or for tests.
        """
        return self._gateway.call("POST", "/v1/cloud/sign-up", locals())

    def template(self, *, device: str, template: str) -> CloudTemplate:
        """Read one message template at Meta.

        device: The id of a device, or `default` for the only one there is.
        template: Meta's id of the template, from `cloud.templates`.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/cloud/templates/{template}", locals())

    def templates(self, *, device: str, after: str | None = UNSET, category: str | None = UNSET, language: str | None = UNSET, limit: int | None = UNSET, name: str | None = UNSET, status: str | None = UNSET) -> CloudTemplatePage:
        """List the message templates at Meta and whether they are approved.

        device: The id of a device, or `default` for the only one there is.
        after: Goes on after an earlier page.
        category: `MARKETING`, `UTILITY` or `AUTHENTICATION`.
        language: Such as `id` or `en_US`.
        limit: At most this many, 100 when left out.
        name: Only the templates of this name.
        status: Such as `APPROVED`, `PENDING` or `REJECTED`.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/cloud/templates", locals())

    def token(self, *, device: str) -> Any:
        """Ask Meta what the token of a device may do and until when it works.

        device: The id of a device, or `default` for the only one there is.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/cloud/token", locals())

    def upload_media(self, *, device: str, file: Media, idempotency_key: str | None = None) -> CloudMedia:
        """Put a file with Meta for 30 days, to name it in a template by its id. Other messages upload their files by themselves.

        device: The id of a device, or `default` for the only one there is.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/cloud/media", locals())

    def verify_code(self, *, device: str, code: str, idempotency_key: str | None = None) -> Done:
        """Prove that the number is yours with the code that came by SMS or by voice.

        device: The id of a device, or `default` for the only one there is.
        code: The digits that came by SMS or by voice.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/cloud/verify-code", locals())


class CodesApi(Methods):
    def check(self, *, device: str, code: str, to: Address, idempotency_key: str | None = None) -> CodeChecked:
        """Ask whether a person typed the right login code. It works once, and five wrong tries end it.

        device: The id of a device, or `default` for the only one there is.
        code: What the person typed. Spaces do not matter.
        to: The phone number the code went to.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/codes/check", locals())

    def send(self, *, device: str, to: Address, app: str | None = UNSET, digits: int | None = UNSET, minutes: int | None = UNSET, text: str | None = UNSET, idempotency_key: str | None = None) -> CodeSent:
        """Send a login code. WavePost makes it, and your app never has to keep it.

        device: The id of a device, or `default` for the only one there is.
        to: The phone number with its country code.
        app: The name of your app, for the text.
        digits: How many digits, 4 to 8. 6 when left out.
        minutes: How long it works, 1 to 60 minutes. 5 when left out.
        text: Your own text, in any language, with `{{code}}` in it. `{{app}}` and `{{minutes}}` are filled in too. From a number on the official API people get the words of Meta's template in its place.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/codes", locals())


class CommunitiesApi(Methods):
    def add(self, *, device: str, community: str, participants: List[str], idempotency_key: str | None = None) -> List[Change]:
        """Add people to a community. They land in its announcement group.

        device: The id of a device, or `default` for the only one there is.
        community: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        participants: The people it is about: phone numbers or ids.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/communities/{community}/participants", locals())

    def close(self, *, device: str, community: str, idempotency_key: str | None = None) -> Done:
        """Close a community. Its groups stay.

        device: The id of a device, or `default` for the only one there is.
        community: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        """
        return self._gateway.call("DELETE", "/v1/devices/{device}/communities/{community}", locals())

    def create(self, *, device: str, name: str, approve_members: bool = UNSET, description: str | None = UNSET, members_can_add_groups: bool = UNSET, idempotency_key: str | None = None) -> Group:
        """Create a community.

        device: The id of a device, or `default` for the only one there is.
        name: The name of the community.
        approve_members: People need approval before they join.
        description: What the community is about.
        members_can_add_groups: Members may add groups without being admin.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/communities", locals())

    def demote(self, *, device: str, community: str, participants: List[str], idempotency_key: str | None = None) -> List[Change]:
        """Take the admin rights of a community from people.

        device: The id of a device, or `default` for the only one there is.
        community: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        participants: The people it is about: phone numbers or ids.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/communities/{community}/admins/demote", locals())

    def groups(self, *, device: str, community: str) -> List[Group]:
        """List the groups of a community.

        device: The id of a device, or `default` for the only one there is.
        community: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/communities/{community}/groups", locals())

    def join_group(self, *, device: str, community: str, group: str, idempotency_key: str | None = None) -> Group:
        """Join a group of a community this number is in.

        device: The id of a device, or `default` for the only one there is.
        community: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        group: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/communities/{community}/groups/{group}/join", locals())

    def link(self, *, device: str, community: str, groups: List[str], idempotency_key: str | None = None) -> Linked:
        """Move existing groups into a community.

        device: The id of a device, or `default` for the only one there is.
        community: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        groups: The ids of the groups.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/communities/{community}/groups", locals())

    def list(self, *, device: str) -> List[Group]:
        """List the communities this number is in.

        device: The id of a device, or `default` for the only one there is.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/communities", locals())

    def participants(self, *, device: str, community: str) -> List[Participant]:
        """List everyone in the groups of a community.

        device: The id of a device, or `default` for the only one there is.
        community: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/communities/{community}/participants", locals())

    def promote(self, *, device: str, community: str, participants: List[str], idempotency_key: str | None = None) -> List[Change]:
        """Make people admins of a community.

        device: The id of a device, or `default` for the only one there is.
        community: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        participants: The people it is about: phone numbers or ids.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/communities/{community}/admins", locals())

    def remove(self, *, device: str, community: str, participants: List[str], idempotency_key: str | None = None) -> List[Change]:
        """Remove people from a community and all its groups.

        device: The id of a device, or `default` for the only one there is.
        community: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        participants: The people it is about: phone numbers or ids.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/communities/{community}/participants/remove", locals())

    def unlink(self, *, device: str, community: str, groups: List[str], remove_orphans: bool = UNSET, idempotency_key: str | None = None) -> Linked:
        """Take groups out of a community.

        device: The id of a device, or `default` for the only one there is.
        community: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        groups: The ids of the groups.
        remove_orphans: Also remove people who are in none of the other groups.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/communities/{community}/groups/unlink", locals())


class ContactsApi(Methods):
    def block(self, *, device: str, contact: str, idempotency_key: str | None = None) -> Done:
        """Block a person.

        device: The id of a device, or `default` for the only one there is.
        contact: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/contacts/{contact}/block", locals())

    def blocked(self, *, device: str) -> List[Blocked]:
        """List the blocked people.

        device: The id of a device, or `default` for the only one there is.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/blocks", locals())

    def by_username(self, *, device: str, username: str, key: str | None = UNSET) -> Found2:
        """Find a person by WhatsApp username.

        device: The id of a device, or `default` for the only one there is.
        username: The WhatsApp username, with or without `@`.
        key: The key some people ask for before a stranger may write to them.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/usernames/{username}", locals())

    def check(self, *, device: str, phones: List[Address], idempotency_key: str | None = None) -> List[Checked2]:
        """Check which numbers are on WhatsApp.

        device: The id of a device, or `default` for the only one there is.
        phones: At most 500 at a time.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/contacts/check", locals())

    def erase(self, *, device: str, contact: str, idempotency_key: str | None = None) -> Erased:
        """Erase everything stored here about a person, also in the search index and in the log of your webhooks. Their wish to get no bulk messages stays, and so does what is on phones.

        device: The id of a device, or `default` for the only one there is.
        contact: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        """
        return self._gateway.call("DELETE", "/v1/devices/{device}/contacts/{contact}/data", locals())

    def export(self, *, device: str, contact: str, before: int | None = UNSET, limit: int | None = UNSET) -> Dossier:
        """Everything stored about a person: messages, reactions, votes and calls. For somebody who asks for their data.

        device: The id of a device, or `default` for the only one there is.
        contact: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        before: `next` of the answer before this one.
        limit: Messages in one answer, at most 1000.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/contacts/{contact}/data", locals())

    def get(self, *, device: str, contact: str) -> Contact:
        """Read what is stored about a person. `contacts.info` asks WhatsApp instead.

        device: The id of a device, or `default` for the only one there is.
        contact: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/contacts/{contact}", locals())

    def info(self, *, device: str, contact: str) -> PersonAnswer:
        """Read what WhatsApp shows about a person: about text, business name and devices.

        device: The id of a device, or `default` for the only one there is.
        contact: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/contacts/{contact}/info", locals())

    def list(self, *, device: str, blocked: bool | None = UNSET, field: str | None = UNSET, limit: int | None = UNSET, offset: int = UNSET, query: str | None = UNSET, saved: bool | None = UNSET) -> Contacts:
        """List the people this device knows by name, from the phone's address book and from chats.

        device: The id of a device, or `default` for the only one there is.
        blocked: Only people this number blocked, or only people it did not block.
        field: Only people with this own field, as `name=value`, such as `city=Lisbon`.
        limit: 1 to 1000, 100 when left out.
        offset: How many to leave out from the beginning, for the next page.
        query: Part of a name, a username, a number or a hidden id.
        saved: Only people in the address book of the phone, or only people who are not in it.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/contacts", locals())

    def mute_status(self, *, device: str, contact: str, idempotency_key: str | None = None) -> Done:
        """Hide the statuses of a person.

        device: The id of a device, or `default` for the only one there is.
        contact: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/contacts/{contact}/status-mute", locals())

    def picture(self, *, device: str, contact: str, small: bool = UNSET) -> Picture:
        """Read the address of a person's profile picture.

        device: The id of a device, or `default` for the only one there is.
        contact: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        small: The small picture, which arrives faster.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/contacts/{contact}/picture", locals())

    def presence(self, *, device: str, contact: str) -> Seen:
        """Ask whether a person is online now, or when they last were. WhatsApp answers this only to a number that shows as online itself, so this number shows as online for that moment.

        device: The id of a device, or `default` for the only one there is.
        contact: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/contacts/{contact}/presence", locals())

    def remove(self, *, device: str, contact: str, idempotency_key: str | None = None) -> Done:
        """Remove a person from the address book of this number.

        device: The id of a device, or `default` for the only one there is.
        contact: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        """
        return self._gateway.call("DELETE", "/v1/devices/{device}/contacts/{contact}", locals())

    def report(self, *, device: str, contact: str, idempotency_key: str | None = None) -> Done:
        """Report a person to WhatsApp as spam, with their newest message as the proof. `contacts.block` blocks them as well.

        device: The id of a device, or `default` for the only one there is.
        contact: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/contacts/{contact}/report", locals())

    def save(self, *, device: str, contact: str, name: str, first_name: str | None = UNSET, on_phone: bool = UNSET, idempotency_key: str | None = None) -> Done:
        """Save a person in the address book of this number.

        device: The id of a device, or `default` for the only one there is.
        contact: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        name: The full name for the address book.
        first_name: The short name, which the app uses when it speaks to somebody.
        on_phone: Also save it in the address book of the phone.
        """
        return self._gateway.call("PUT", "/v1/devices/{device}/contacts/{contact}", locals())

    def set_fields(self, *, device: str, contact: str, fields: Dict[str, Any], idempotency_key: str | None = None) -> AllFields:
        """Keep your own fields about a person, such as a customer number. They stay on this server, come with every message of this person in your webhooks, and the list of contacts can be searched by them.

        device: The id of a device, or `default` for the only one there is.
        contact: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        fields: Only the fields that change, such as `{"customer": 4711, "city": "Lisbon"}`. `null` takes one away.
        """
        return self._gateway.call("PATCH", "/v1/devices/{device}/contacts/{contact}/fields", locals())

    def set_note(self, *, device: str, contact: str, note: str, idempotency_key: str | None = None) -> Done:
        """Write a note about a person. It stays on this server.

        device: The id of a device, or `default` for the only one there is.
        contact: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        note: An empty note removes it.
        """
        return self._gateway.call("PUT", "/v1/devices/{device}/contacts/{contact}/note", locals())

    def unblock(self, *, device: str, contact: str, idempotency_key: str | None = None) -> Done:
        """Unblock a person.

        device: The id of a device, or `default` for the only one there is.
        contact: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        """
        return self._gateway.call("DELETE", "/v1/devices/{device}/contacts/{contact}/block", locals())

    def unmute_status(self, *, device: str, contact: str, idempotency_key: str | None = None) -> Done:
        """Show the statuses of a person again.

        device: The id of a device, or `default` for the only one there is.
        contact: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        """
        return self._gateway.call("DELETE", "/v1/devices/{device}/contacts/{contact}/status-mute", locals())

    def unwatch(self, *, device: str, contact: str, idempotency_key: str | None = None) -> Done:
        """Stop following when a person is online.

        device: The id of a device, or `default` for the only one there is.
        contact: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        """
        return self._gateway.call("DELETE", "/v1/devices/{device}/contacts/{contact}/watch", locals())

    def watch(self, *, device: str, contact: str, idempotency_key: str | None = None) -> Done:
        """Follow when a person is online, told as `presence` events while your number shows as online too.

        device: The id of a device, or `default` for the only one there is.
        contact: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/contacts/{contact}/watch", locals())


class DevicesApi(Methods):
    def answer_passkey(self, *, device: str, id: str, rawId: str, response: PasskeyProof, type: str, idempotency_key: str | None = None) -> Done:
        """Pass on what the browser answered to the passkey challenge.

        device: The id of a device, or `default` for the only one there is.
        id: The id of the message, from the answer to sending it or from an event.
        rawId: As the browser gives it.
        response: As the browser gives it.
        type: As the browser gives it: `public-key`.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/passkey", locals())

    def bucket(self, *, device: str) -> OwnBucket:
        """Read the bucket that gets a copy of the files of one device.

        device: The id of a device, or `default` for the only one there is.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/bucket", locals())

    def change_settings(self, *, device: str, allow_other_number: bool = UNSET, code_template: CodeTemplate | None = UNSET, fetch_files_mb: int = UNSET, fields: Dict[str, Any] = UNSET, history_days: int | None = UNSET, history_mb: int | None = UNSET, icon_on_phone: Icon = UNSET, ignore_channels: bool = UNSET, ignore_groups: bool = UNSET, ignore_statuses: bool = UNSET, important_template: ImportantTemplate | None = UNSET, important_via: str | None = UNSET, keep_deleted: bool = UNSET, keep_per_chat: int | None = UNSET, link_previews: bool = UNSET, mark_read: bool = UNSET, name_on_phone: str | None = UNSET, new_chats_per_day: int | None = UNSET, new_chats_per_minute: int | None = UNSET, only_send: bool = UNSET, opt_in_words: List[str] = UNSET, opt_out_reply: str | None = UNSET, opt_out_words: List[str] = UNSET, read_on_answer: bool = UNSET, reconnect_tries: int | None = UNSET, refused_files: List[str] = UNSET, reject_call_reply: str | None = UNSET, reject_calls: bool = UNSET, self_test_hours: int = UNSET, send_hours: Hours | None = UNSET, show_online: bool = UNSET, tags: List[str] = UNSET, tell_offline_after: int = UNSET, idempotency_key: str | None = None) -> DeviceSettings:
        """Change how a device behaves. Only the fields you send change.

        device: The id of a device, or `default` for the only one there is.
        allow_other_number: Let another number take over this device with its chats and history. Without it, WavePost unlinks the other number again, so the chats of two numbers never mix.
        code_template: For a number on the official API: the template at Meta that carries its login codes. Meta takes codes in no other message. It is of the category `AUTHENTICATION`, with a button that copies the code.
        fetch_files_mb: Fetch each file that arrives at once, when it has at most so many megabytes. 0 leaves it with WhatsApp until somebody opens it, and WhatsApp removes old files.
        fields: Your own notes about this device, such as `{"branch": "Lisbon", "customer": 4711}`. WhatsApp never sees them.
        history_days: How many days of earlier messages the phone hands over when the number is linked, up to 1095. 0 takes none, and left out WhatsApp chooses. It counts the next time the number is linked.
        history_mb: How many megabytes of earlier messages the phone may hand over at most when the number is linked, up to 102400. Left out, WhatsApp chooses. It counts the next time the number is linked.
        icon_on_phone: The picture beside that name. It counts the next time the number is linked. With `history_days` above 90 it is always the one of Windows.
        ignore_channels: Posts in channels are not stored and not told.
        ignore_groups: Do not store messages of groups, and send no webhooks for them.
        ignore_statuses: Statuses of contacts are not stored and not told.
        important_template: For `important_via` on the official API: a template at Meta with one blank, which takes the whole text. Meta wants one for people who did not write to that number in the last 24 hours.
        important_via: The device that carries the messages marked `important` while WhatsApp restricts this number or its phone is logged out: one on the official API, or one that hands its messages to your program, for SMS for example.
        keep_deleted: Keep the words and the file of a message that its writer deletes for everyone. `deleted_at` says that it was deleted.
        keep_per_chat: Keep only so many of the newest messages in each chat. Older ones are removed once an hour. Without a number the settings of the server decide.
        link_previews: Show a preview of the first link in every text this number sends, also when the request does not ask for one.
        mark_read: Send read receipts for every message that arrives.
        name_on_phone: The name your phone shows for WavePost under Linked devices. It counts the next time the number is linked.
        new_chats_per_day: New chats this device may start per day. When left out it grows with the age of the link: 20 on the first day, no limit after a month. 0 means no limit.
        new_chats_per_minute: New chats this device may start per minute. The server's setting counts when left out. 0 means no limit.
        only_send: This number only sends. What people write to it stays on the phone: it is not stored here, not told to your programs and sets off no rule. Receipts still come, and the words that end the blasts still work.
        opt_in_words: Whoever sends exactly one of these words gets blasts again.
        opt_out_reply: Sent once to a person who opts out.
        opt_out_words: Whoever sends exactly one of these words gets no more blasts.
        read_on_answer: Mark a chat as read when this number writes in it, the way a phone does. People see then that you read them.
        reconnect_tries: How many times in a row WavePost opens a lost connection anew before it leaves the device stopped. 0 stops it at the first cut. Without a number it never gives up.
        refused_files: Files that are never fetched from WhatsApp, by ending or by type, such as `exe`, `apk` or `application/zip`.
        reject_call_reply: Sent to the caller after a declined call.
        reject_calls: Decline every incoming call.
        self_test_hours: Every so many hours the number sends a message to itself, which deletes itself again. When WhatsApp does not answer it, the connection is opened anew. 0 means never.
        send_hours: The hours in which this number writes to people who did not write in the last 24 hours. Outside of them such a message waits for the next opening. Answers go out at any time, and so does a message with `any_hour`.
        show_online: Show this number as online all the time. Its phone stays silent for new messages then.
        tags: Your own tags, to find and group your devices by, such as `north` or `test`.
        tell_offline_after: Seconds a number may be away before `device.disconnected` tells your programs. A cut that ends sooner stays quiet. 0 tells every cut at once.
        """
        return self._gateway.call("PATCH", "/v1/devices/{device}/settings", locals())

    def check_proxy(self, *, device: str, proxy: str | None = UNSET, idempotency_key: str | None = None) -> Checked:
        """Check whether WhatsApp can be reached through a proxy, and from which address and country it leaves.

        device: The id of a device, or `default` for the only one there is.
        proxy: Try this address instead of the one in use.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/proxy/check", locals())

    def confirm_passkey(self, *, device: str, idempotency_key: str | None = None) -> Done:
        """Confirm that the phone shows the same code.

        device: The id of a device, or `default` for the only one there is.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/passkey/confirm", locals())

    def create(self, *, id: str | None = UNSET, proxy: str | None = UNSET, webhook: Wish | None = UNSET, idempotency_key: str | None = None) -> Device:
        """Add a device. Link a number to it with the QR code or a pairing code.

        id: Your own name for it, such as `shop`. One is made up when you leave it out.
        proxy: Go to WhatsApp through this proxy, such as `socks5://user:password@host:1080`.
        webhook: Where to send the events of this device. More webhooks can be added later.
        """
        return self._gateway.call("POST", "/v1/devices", locals())

    def delete(self, *, device: str, keep_link: bool = UNSET, idempotency_key: str | None = None) -> Unlinked:
        """Log a device out and delete it with its messages.

        device: The id of a device, or `default` for the only one there is.
        keep_link: Delete it here and say nothing to WhatsApp, so that the phone goes on listing it. For a number whose session runs somewhere else now.
        """
        return self._gateway.call("DELETE", "/v1/devices/{device}", locals())

    def end_link_page(self, *, device: str, idempotency_key: str | None = None) -> Done:
        """End the link for linking before its time.

        device: The id of a device, or `default` for the only one there is.
        """
        return self._gateway.call("DELETE", "/v1/devices/{device}/link-page", locals())

    def export(self, *, device: str, password: str, with_files: bool = UNSET, idempotency_key: str | None = None) -> HTTPResponse:
        """Put one number into one sealed file, with its keys, messages and settings, to go on with it on another server.

        device: The id of a device, or `default` for the only one there is.
        password: Seals the file, with 12 characters or more. The file holds the keys of the number, so nobody may open it without this.
        with_files: Take the files of its messages along.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/export", locals(), file=True)

    def get(self, *, device: str, wait_seconds: int = UNSET) -> Device:
        """Read one device, or wait until it is connected.

        device: The id of a device, or `default` for the only one there is.
        wait_seconds: Answer once the number is connected, and after so many seconds at the latest, up to 50. `state` says which it was.
        """
        return self._gateway.call("GET", "/v1/devices/{device}", locals())

    def health(self, *, device: str) -> Condition:
        """Read how a number is doing, in words: the connection, a restriction, what failed, how many people answer, and what to do about it.

        device: The id of a device, or `default` for the only one there is.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/health", locals())

    def import_(self, *, file: str, password: str, id: str | None = UNSET, start: bool = UNSET, idempotency_key: str | None = None) -> Carried:
        """Bring in one number from a file of `devices.export`. It goes on without a new QR code.

        file: The id of the file, from `media.upload`.
        password: The password it was sealed with.
        id: Another id for the device. It keeps its own when left out.
        start: Connect at once. Send `false` while the number still runs in its old place: WhatsApp allows it in one at a time.
        """
        return self._gateway.call("POST", "/v1/devices/import", locals())

    def link_page(self, *, device: str) -> LinkPage:
        """Read until when the link for linking works, how many tries are left and whether a number was linked with it.

        device: The id of a device, or `default` for the only one there is.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/link-page", locals())

    def list(self, *, search: str | None = UNSET, state: str | None = UNSET, tag: str | None = UNSET) -> List[Device]:
        """List the devices and how each one is doing.

        search: A part of the id, the name or the number.
        state: Such as `logged_in` or `disconnected`.
        tag: Only devices with this tag.
        """
        return self._gateway.call("GET", "/v1/devices", locals())

    def log(self, *, device: str) -> List[Line]:
        """Read the last warnings and errors about one device, newest first. `server.log` has those of the whole server.

        device: The id of a device, or `default` for the only one there is.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/log", locals())

    def logout(self, *, device: str, idempotency_key: str | None = None) -> Unlinked:
        """Unlink the number and keep the device.

        device: The id of a device, or `default` for the only one there is.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/logout", locals())

    def make_link_page(self, *, device: str, hours: int | None = UNSET, name: str | None = UNSET, tries: int | None = UNSET, idempotency_key: str | None = None) -> LinkPage:
        """Make a link that somebody opens to link their own number here, without a key. It works once, and a new one ends the one before it.

        device: The id of a device, or `default` for the only one there is.
        hours: How long the link works, from 1 to 168 hours. 24 when you leave it out.
        name: Who asks for the number, such as the name of your company. The page shows it.
        tries: How many times somebody may ask for codes, from 1 to 20. 5 when you leave it out.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/link-page", locals())

    def new_chat_limit(self, *, device: str) -> NewChatLimit:
        """Ask WhatsApp how many new chats this number may still start, and whether and until when it refuses them.

        device: The id of a device, or `default` for the only one there is.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/new-chat-limit", locals())

    def new_chats(self, *, device: str, days: int | None = UNSET) -> NewChats:
        """See how many new people a number wrote to each day, how many answered, and when WhatsApp held it back.

        device: The id of a device, or `default` for the only one there is.
        days: How many days to look back, up to 90.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/new-chats", locals())

    def pair_code(self, *, device: str, phone: str, idempotency_key: str | None = None) -> PairCode:
        """Get a code to type on the phone instead of scanning.

        device: The id of a device, or `default` for the only one there is.
        phone: The number to link, with country code.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/pair-code", locals())

    def passkey(self, *, device: str) -> PasskeyStep:
        """Read whether linking waits for a passkey, with the challenge for the browser.

        device: The id of a device, or `default` for the only one there is.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/passkey", locals())

    def proxy(self, *, device: str) -> ProxyInfo:
        """Read which proxy a device goes through.

        device: The id of a device, or `default` for the only one there is.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/proxy", locals())

    def purge(self, *, unused_days: int, dry_run: bool = UNSET, idempotency_key: str | None = None) -> Purged:
        """Find the numbers nobody used for some days, and delete them with their messages when you say so.

        unused_days: Numbers that sent and got nothing for so many days, and that are not connected now.
        dry_run: Only tell which ones it would delete. Send `false` to delete them.
        """
        return self._gateway.call("POST", "/v1/devices/purge", locals())

    def qr(self, *, device: str) -> Scan:
        """Get the QR code that links a number to this device.

        device: The id of a device, or `default` for the only one there is.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/qr", locals())

    def reconnect(self, *, device: str, idempotency_key: str | None = None) -> Done:
        """Close the connection to WhatsApp and open a new one.

        device: The id of a device, or `default` for the only one there is.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/reconnect", locals())

    def remove_bucket(self, *, device: str, idempotency_key: str | None = None) -> Done:
        """Stop copying files into the bucket of one device. What is there stays there.

        device: The id of a device, or `default` for the only one there is.
        """
        return self._gateway.call("DELETE", "/v1/devices/{device}/bucket", locals())

    def resync(self, *, device: str, only_new: bool = UNSET, idempotency_key: str | None = None) -> Resynced:
        """Fetch the chats, contacts, labels and settings of the phone again, when they went out of step.

        device: The id of a device, or `default` for the only one there is.
        only_new: Only the changes since the last time, instead of everything.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/resync", locals())

    def set_bucket(self, *, device: str, bucket: str, key_id: str, secret: str, endpoint: str | None = UNSET, in_path: bool = UNSET, prefix: str = UNSET, region: str | None = UNSET, idempotency_key: str | None = None) -> OwnBucket:
        """Copy every file of one device into a bucket of its own (Amazon S3, MinIO, R2). It is tried before it is kept.

        device: The id of a device, or `default` for the only one there is.
        bucket: The name of the bucket.
        key_id: The id of the access key.
        secret: The secret of the access key. Nothing shows it again.
        endpoint: The address of the server, such as `https://minio.example.com`. Amazon S3 when left out.
        in_path: The name of the bucket always stands in the path of the address.
        prefix: In front of the name of every file, such as `whatsapp/shop`.
        region: Such as `ap-southeast-3`. Your own server rarely needs one.
        """
        return self._gateway.call("PUT", "/v1/devices/{device}/bucket", locals())

    def set_proxy(self, *, device: str, proxy: str | None = UNSET, idempotency_key: str | None = None) -> ProxyInfo:
        """Give a device its own proxy, or take it away. A connected device connects again.

        device: The id of a device, or `default` for the only one there is.
        proxy: Such as `socks5://user:password@host:1080`. Also http and https. Nothing removes it, and the number goes through one of the shared list again. `direct` goes without any proxy, whatever the list holds.
        """
        return self._gateway.call("PUT", "/v1/devices/{device}/proxy", locals())

    def set_webhook(self, *, device: str, accept_invalid_certificate: bool = UNSET, chats: List[Address] = UNSET, collect_seconds: int = UNSET, embed_files_mb: int = UNSET, embed_raw: bool = UNSET, event_in_address: bool = UNSET, events: List[str] = UNSET, form: Form = UNSET, headers: Dict[str, str] = UNSET, kinds: List[str] = UNSET, once: bool = UNSET, pause_after_failures: int = UNSET, paused: bool = UNSET, retries: int | None = UNSET, retry_same_wait: bool = UNSET, retry_wait_seconds: int | None = UNSET, secret: str | None = UNSET, skip_channels: bool = UNSET, skip_direct: bool = UNSET, skip_groups: bool = UNSET, skip_own: bool = UNSET, skip_statuses: bool = UNSET, until: int | None = UNSET, url: str = UNSET, idempotency_key: str | None = None) -> Webhook:
        """Change the device's own webhook. An empty url turns it off. A new url clears the secret and headers unless you send them too.

        device: The id of a device, or `default` for the only one there is.
        accept_invalid_certificate: Accept a certificate that cannot be verified. Only for a receiver on your own network.
        chats: Only events of these chats. Empty means every chat.
        collect_seconds: Wait this many seconds after a message for more of the same chat, and give them in one event. Its `payload` is the first message, and `payload.messages` holds all of them. After a minute the event goes out in any case.
        embed_files_mb: Put the file of a message into its event as base64 when it is at most this many megabytes. Zero puts in none.
        embed_raw: Put the message as WhatsApp sent it into its event as `payload.raw`, in the same JSON that `messages.raw` gives, where bytes are base64. Missing when `messages.raw` has nothing for it either.
        event_in_address: Put the name of the event behind the address, such as `/messages-upsert`. Only with the form of Evolution API.
        events: Event names, or `message.*` for a group of them. Empty means every event but `message.sent`, so that a bot that answers everything never answers itself.
        form: Whose form the events have. With `evolution_api` a receiver that was written for Evolution API goes on without a change, and `events` takes its names, such as `MESSAGES_UPSERT`. With `waha` the same goes for WAHA and names such as `message.any`, with `openwa` for OpenWA and names such as `message.received`, and with `wuzapi` or `wuzapi_json` for WuzAPI and names such as `ReadReceipt`. With `google_sheets` every message that came or went is a row in your Google Sheet: `url` is the address of the script in it and `secret` the key in that script.
        headers: Extra headers for the receiver, such as an authorization.
        kinds: Only messages of these kinds, such as `text` or `image`. Empty means every kind. Other events are not affected.
        once: Take one event and no more, for a program that asks something and waits for the answer. The webhook is gone when that event was delivered or given up.
        pause_after_failures: Pause this webhook by itself when this many events in a row could not be delivered. Zero never does. What comes meanwhile waits for up to a week, and one event is tried again at least every five minutes. When it is taken, all go on in their order. Saving the webhook, for example with `paused: false`, lets them go on at once.
        paused: The webhook stays and gets nothing.
        retries: How many times an event is sent again when the receiver does not take it. Zero means one try and no more. Left out, it is ten times within about a day.
        retry_same_wait: Wait equally long before every new try: `retry_wait_seconds`, or five seconds without it.
        retry_wait_seconds: Seconds before the second try. Each later wait is twice as long as the one before, up to eight hours. Left out, the waits go from five seconds to eight hours.
        secret: Signs every request. The server's own secret is used when you leave it out.
        skip_channels: Nothing from channels.
        skip_direct: Leave out chats with one person.
        skip_groups: Nothing from groups.
        skip_own: Leave out what this number sent itself.
        skip_statuses: No statuses of contacts.
        until: Gone after this moment, in Unix seconds.
        url: Where to send the events. Several addresses are separated by commas. A queue server can stand here too: `amqp://user:password@host/vhost?queue=name` for RabbitMQ, `nats://host/subject`, `kafka://host/topic`, `sqs://key:secret@sqs.region.amazonaws.com/account/queue` or `pusher://key:secret@host/app`. Its password is shown as `***`, and stays as it is when you save it that way.
        """
        return self._gateway.call("PATCH", "/v1/devices/{device}/webhook", locals())

    def settings(self, *, device: str) -> DeviceSettings:
        """Read how a device behaves: pace, opt-out words, calls and what it ignores.

        device: The id of a device, or `default` for the only one there is.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/settings", locals())

    def start(self, *, device: str, idempotency_key: str | None = None) -> Done:
        """Connect a stopped device again.

        device: The id of a device, or `default` for the only one there is.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/start", locals())

    def start_many(self, *, devices: List[str] | None = UNSET, idempotency_key: str | None = None) -> List[Switched]:
        """Start several devices in one step, one after another.

        devices: The ids. Leave it out for every device that this key may use.
        """
        return self._gateway.call("POST", "/v1/devices/start", locals())

    def stats(self, *, device: str, chat: str | None = UNSET, days: int | None = UNSET, each: Literal["day", "hour"] = UNSET, time_zone: str | None = UNSET) -> Stats:
        """Count the messages of one number, or of one chat: by day or hour, by kind, and who writes most.

        device: The id of a device, or `default` for the only one there is.
        chat: Only this chat. For a group the answer also says who wrote most.
        days: This many days, today included: 1 to 366, 30 when left out.
        each: One number per day, or per hour for at most 31 days.
        time_zone: Such as `Europe/London`. Where a day begins depends on it. UTC when left out.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/stats", locals())

    def stop(self, *, device: str, idempotency_key: str | None = None) -> Done:
        """Close the connection and leave the device stopped, also after a restart. The number stays linked, and messages wait until it is started.

        device: The id of a device, or `default` for the only one there is.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/stop", locals())

    def stop_many(self, *, devices: List[str] | None = UNSET, idempotency_key: str | None = None) -> List[Switched]:
        """Stop several devices in one step. They stay linked, and messages wait until they are started.

        devices: The ids. Leave it out for every device that this key may use.
        """
        return self._gateway.call("POST", "/v1/devices/stop", locals())

    def tags(self) -> List[Tag]:
        """List the tags of your devices, and which device has which. `devices.change_settings` sets them."""
        return self._gateway.call("GET", "/v1/tags", locals())

    def test(self, *, device: str, idempotency_key: str | None = None) -> SelfTest:
        """Test a number: it sends a message to itself, which deletes itself again. When WhatsApp does not answer, the connection is opened anew.

        device: The id of a device, or `default` for the only one there is.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/test", locals())

    def test_bucket(self, *, device: str, idempotency_key: str | None = None) -> Done:
        """Write, read and remove a small file in the bucket of one device.

        device: The id of a device, or `default` for the only one there is.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/bucket/test", locals())

    def webhook(self, *, device: str) -> Webhook:
        """Read the device's own webhook.

        device: The id of a device, or `default` for the only one there is.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/webhook", locals())


class EventsApi(Methods):
    def list(self, *, after: int | None = UNSET, device: str | None = UNSET, events: str | None = UNSET, limit: int | None = UNSET, wait_seconds: int = UNSET) -> List[Event]:
        """Read what happened since the last event you know, or wait for the next one. The live stream is at `/v1/events`.

        after: The `id` of the last event you have. 0 starts at the oldest that is kept, and so does leaving it out, except together with `wait_seconds`: that starts now.
        device: Only what happens on this device.
        events: Only these, with commas between them: `message`, or `message.*` for a group of them. `message` is one that came in.
        limit: 1 to 1000, 100 when left out.
        wait_seconds: Wait up to this long, 1 to 50 seconds, when nothing has happened yet. The answer comes with the first event.
        """
        return self._gateway.call("GET", "/v1/events/log", locals())


class FollowUpsApi(Methods):
    def create(self, *, device: str, name: str, steps: List[FollowUpStep], idempotency_key: str | None = None) -> FollowUp:
        """Write a follow-up: a few messages that go out one after the other until the person answers.

        device: The id of a device, or `default` for the only one there is.
        name: What you call the follow-up in lists.
        steps: 1 to 20 messages, in their order.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/follow-ups", locals())

    def delete(self, *, device: str, id: str, idempotency_key: str | None = None) -> Done:
        """Delete a follow-up. Nobody gets the rest of it.

        device: The id of a device, or `default` for the only one there is.
        id: The id of the follow-up, from `follow_ups.list`.
        """
        return self._gateway.call("DELETE", "/v1/devices/{device}/follow-ups/{id}", locals())

    def get(self, *, device: str, id: str) -> FollowUp:
        """Read one follow-up.

        device: The id of a device, or `default` for the only one there is.
        id: The id of the follow-up, from `follow_ups.list`.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/follow-ups/{id}", locals())

    def list(self, *, device: str) -> List[FollowUp]:
        """List the follow-ups with how many people answered.

        device: The id of a device, or `default` for the only one there is.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/follow-ups", locals())

    def people(self, *, device: str, id: str, before: int | None = UNSET, limit: int | None = UNSET, status: str | None = UNSET) -> List[FollowUpPerson]:
        """List the people of a follow-up and where each one stands, newest first.

        device: The id of a device, or `default` for the only one there is.
        id: The id of the follow-up, from `follow_ups.list`.
        before: The `n` of the last one you have, for the next page.
        limit: 1 to 500, 100 when left out.
        status: Only people in this state: `waiting`, `answered`, `completed`, `stopped`, `opted_out` or `failed`.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/follow-ups/{id}/people", locals())

    def start(self, *, device: str, id: str, people: List[FollowUpsStartPeopleItem], idempotency_key: str | None = None) -> FollowUpStarted:
        """Start a follow-up for one or more people. It ends for each as soon as they answer.

        device: The id of a device, or `default` for the only one there is.
        id: The id of the follow-up, from `follow_ups.list`.
        people: 1 to 10,000 people. `{{name}}` is filled in by itself for somebody you know by name.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/follow-ups/{id}/start", locals())

    def stop(self, *, device: str, id: str, to: List[str] | None = UNSET, idempotency_key: str | None = None) -> Ended:
        """End a follow-up for some people, or for everyone who still waits.

        device: The id of a device, or `default` for the only one there is.
        id: The id of the follow-up, from `follow_ups.list`.
        to: The people it ends for. Everyone who still waits when left out.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/follow-ups/{id}/stop", locals())

    def update(self, *, device: str, id: str, name: str = UNSET, steps: List[FollowUpsUpdateStepsItem] = UNSET, idempotency_key: str | None = None) -> FollowUp:
        """Change a follow-up. People in the middle of it go on with the new messages.

        device: The id of a device, or `default` for the only one there is.
        name: What you call the follow-up in lists.
        steps: 1 to 20 messages, in their order.
        """
        return self._gateway.call("PATCH", "/v1/devices/{device}/follow-ups/{id}", locals())


class GroupsApi(Methods):
    def add(self, *, device: str, group: str, participants: List[str], idempotency_key: str | None = None) -> List[Change]:
        """Add people to a group.

        device: The id of a device, or `default` for the only one there is.
        group: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        participants: The people it is about: phone numbers or ids.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/groups/{group}/participants", locals())

    def approve(self, *, device: str, group: str, participants: List[str], idempotency_key: str | None = None) -> List[Change]:
        """Let people in who asked to join a group.

        device: The id of a device, or `default` for the only one there is.
        group: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        participants: The people it is about: phone numbers or ids.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/groups/{group}/requests/approve", locals())

    def create(self, *, device: str, name: str, community: Address | None = UNSET, description: str | None = UNSET, disappearing_seconds: int | None = UNSET, participants: List[Address] = UNSET, settings: GroupWishes = UNSET, idempotency_key: str | None = None) -> Group:
        """Create a group. Whoever could not be added is named in `not_added`.

        device: The id of a device, or `default` for the only one there is.
        name: The name of the group.
        community: Put the new group in this community.
        description: The words under the name of the group. Empty takes them away.
        disappearing_seconds: Messages disappear after this many seconds: 86400, 604800 or 7776000.
        participants: The people to begin with. This number is in it by itself.
        settings: The settings to begin with.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/groups", locals())

    def demote(self, *, device: str, group: str, participants: List[str], idempotency_key: str | None = None) -> List[Change]:
        """Take the admin role from people in a group.

        device: The id of a device, or `default` for the only one there is.
        group: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        participants: The people it is about: phone numbers or ids.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/groups/{group}/participants/demote", locals())

    def describe(self, *, device: str, group: str, description: str = UNSET, idempotency_key: str | None = None) -> Done:
        """Change the description of a group. Leave the text empty to remove it.

        device: The id of a device, or `default` for the only one there is.
        group: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        description: The words under the name of the group. Empty takes them away.
        """
        return self._gateway.call("PUT", "/v1/devices/{device}/groups/{group}/description", locals())

    def get(self, *, device: str, group: str) -> Group:
        """Read one group with its participants and settings.

        device: The id of a device, or `default` for the only one there is.
        group: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/groups/{group}", locals())

    def invite(self, *, device: str, group: str) -> Invite:
        """Read the invite link of a group.

        device: The id of a device, or `default` for the only one there is.
        group: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/groups/{group}/invite", locals())

    def join(self, *, device: str, invite: str, idempotency_key: str | None = None) -> Joined:
        """Join a group with an invite link.

        device: The id of a device, or `default` for the only one there is.
        invite: The link of the group, or the code at its end.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/groups/join", locals())

    def join_private(self, *, device: str, admin: Address, code: str, expires_at: int, group: Address, idempotency_key: str | None = None) -> Joined:
        """Join a group with a private invitation that an admin sent to this number.

        device: The id of a device, or `default` for the only one there is.
        code: The code of the invitation, from the message with it.
        expires_at: When the invitation ends, from the message with it.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/groups/join-private", locals())

    def leave(self, *, device: str, group: str, idempotency_key: str | None = None) -> Done:
        """Leave a group.

        device: The id of a device, or `default` for the only one there is.
        group: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/groups/{group}/leave", locals())

    def list(self, *, device: str, details: bool = UNSET, limit: int | None = UNSET, member: str | None = UNSET, offset: int | None = UNSET, search: str | None = UNSET) -> List[Group]:
        """List the groups this number is in.

        device: The id of a device, or `default` for the only one there is.
        details: Also ask for the people, the settings and the dates.
        limit: 1 or more, in the order of their names. All of them when left out. A shorter answer is the last one.
        member: Only groups with this person in them.
        offset: How many to leave out from the beginning, for the next page.
        search: Only groups with these words in their name.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/groups", locals())

    def member_label(self, *, device: str, group: str, label: str = UNSET, idempotency_key: str | None = None) -> Done:
        """Set the label that members see next to this number in a group.

        device: The id of a device, or `default` for the only one there is.
        group: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        label: The words beside your name in this group. Empty takes them away.
        """
        return self._gateway.call("PUT", "/v1/devices/{device}/groups/{group}/member-label", locals())

    def members_file(self, *, device: str, group: str) -> HTTPResponse:
        """Download the members of a group as a table: phone, name, role, label, username and id.

        device: The id of a device, or `default` for the only one there is.
        group: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/groups/{group}/members.csv", locals(), file=True)

    def picture(self, *, device: str, group: str, community: bool = UNSET, small: bool = UNSET) -> Picture:
        """Read the address of a group's picture.

        device: The id of a device, or `default` for the only one there is.
        group: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        community: Read the picture of the community itself.
        small: The small picture, which arrives faster.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/groups/{group}/picture", locals())

    def preview(self, *, device: str, invite: str) -> Group:
        """Look at a group behind an invite link without joining it.

        device: The id of a device, or `default` for the only one there is.
        invite: The link, or only the code at its end.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/groups/preview", locals())

    def promote(self, *, device: str, group: str, participants: List[str], idempotency_key: str | None = None) -> List[Change]:
        """Make people admin of a group.

        device: The id of a device, or `default` for the only one there is.
        group: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        participants: The people it is about: phone numbers or ids.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/groups/{group}/participants/promote", locals())

    def reject(self, *, device: str, group: str, participants: List[str], idempotency_key: str | None = None) -> List[Change]:
        """Refuse people who asked to join a group.

        device: The id of a device, or `default` for the only one there is.
        group: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        participants: The people it is about: phone numbers or ids.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/groups/{group}/requests/reject", locals())

    def remove(self, *, device: str, group: str, participants: List[str], idempotency_key: str | None = None) -> List[Change]:
        """Remove people from a group.

        device: The id of a device, or `default` for the only one there is.
        group: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        participants: The people it is about: phone numbers or ids.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/groups/{group}/participants/remove", locals())

    def remove_picture(self, *, device: str, group: str, idempotency_key: str | None = None) -> Done:
        """Remove the picture of a group.

        device: The id of a device, or `default` for the only one there is.
        group: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        """
        return self._gateway.call("DELETE", "/v1/devices/{device}/groups/{group}/picture", locals())

    def rename(self, *, device: str, group: str, name: str, idempotency_key: str | None = None) -> Done:
        """Rename a group.

        device: The id of a device, or `default` for the only one there is.
        group: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        name: The name of the group.
        """
        return self._gateway.call("PUT", "/v1/devices/{device}/groups/{group}/name", locals())

    def report(self, *, device: str, group: str, message_ids: List[str], idempotency_key: str | None = None) -> Done:
        """Report messages to the admins of a group.

        device: The id of a device, or `default` for the only one there is.
        group: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        message_ids: The ids of the messages to report.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/groups/{group}/reports", locals())

    def report_to_whatsapp(self, *, device: str, group: str, idempotency_key: str | None = None) -> Done:
        """Report a group to WhatsApp, with its newest message as the proof.

        device: The id of a device, or `default` for the only one there is.
        group: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/groups/{group}/report-to-whatsapp", locals())

    def reports(self, *, device: str, group: str) -> List[Report]:
        """List the messages that members reported to the admins.

        device: The id of a device, or `default` for the only one there is.
        group: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/groups/{group}/reports", locals())

    def requests(self, *, device: str, group: str) -> List[JoinRequest]:
        """List the people who asked to join a group.

        device: The id of a device, or `default` for the only one there is.
        group: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/groups/{group}/requests", locals())

    def reset_invite(self, *, device: str, group: str, idempotency_key: str | None = None) -> Invite:
        """Replace the invite link of a group. The old link stops working.

        device: The id of a device, or `default` for the only one there is.
        group: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/groups/{group}/invite/reset", locals())

    def set_picture(self, *, device: str, group: str, picture: GroupsSetPicturePicture, idempotency_key: str | None = None) -> Done:
        """Change the picture of a group.

        device: The id of a device, or `default` for the only one there is.
        group: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        picture: A file: give `url`, `base64`, or the `id` of an earlier upload. In a multipart request, send the file itself.
        """
        return self._gateway.call("PUT", "/v1/devices/{device}/groups/{group}/picture", locals())

    def settings(self, *, device: str, group: str, admin_reports: bool | None = UNSET, approve_members: bool | None = UNSET, block_frequently_forwarded: bool | None = UNSET, disappearing_seconds: int | None = UNSET, limit_sharing: bool | None = UNSET, members_can_add: bool | None = UNSET, members_can_share_link: bool | None = UNSET, only_admins_edit: bool | None = UNSET, only_admins_send: bool | None = UNSET, share_history: bool | None = UNSET, idempotency_key: str | None = None) -> Done:
        """Change the settings of a group. Only the fields you send change.

        device: The id of a device, or `default` for the only one there is.
        group: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        admin_reports: Members can report messages to the admins.
        approve_members: An admin decides about everybody who wants to join.
        block_frequently_forwarded: Messages that were forwarded many times cannot be sent here.
        disappearing_seconds: 0 turns disappearing messages off.
        limit_sharing: Stop people from saving media and sharing messages outside the group.
        members_can_add: Every member may add people, not only admins.
        members_can_share_link: Every member may see and share the link.
        only_admins_edit: Only admins change the name, the picture and the description.
        only_admins_send: Only admins write.
        share_history: New members can read earlier messages.
        """
        return self._gateway.call("PATCH", "/v1/devices/{device}/groups/{group}/settings", locals())

    def stats(self, *, device: str, group: str, days: int = UNSET) -> GroupStats:
        """Count what each member of a group wrote, when each wrote last, and who stays silent.

        device: The id of a device, or `default` for the only one there is.
        group: The address of the group.
        days: How many days back, today included, up to 366.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/groups/{group}/stats", locals())


class IncomingApi(Methods):
    def create(self, *, device: str, content: Content, to: str, important: bool = UNSET, name: str | None = UNSET, once_by: str | None = UNSET, only_when: Dict[str, str] = UNSET, secret: str | None = UNSET, signature_header: str | None = UNSET, idempotency_key: str | None = None) -> Incoming:
        """Get an address that a shop, a form or a monitor calls. What it sends, as JSON or a form, becomes a message.

        device: The id of a device, or `default` for the only one there is.
        content: The message, with places in any of its texts.
        to: Who gets the message: a phone number, a group, or a place such as `{{customer.phone}}`. A place gives a phone number with its country code, and never a group.
        important: It cannot wait, such as a login code: it goes out at night too, and another way while the number is restricted.
        name: What you call it in lists.
        once_by: What tells one call from another, such as `{{id}}`. The same value sends once, as long as its message is kept.
        only_when: Sends only when each of these fields has this value, such as `{"status": "paid"}`.
        secret: Refuses every call that is not signed with it: HMAC-SHA256 of the body, in hex or base64. A secret that starts with `whsec_` or `v1,whsec_` needs no header, because Supabase, Clerk and others all sign the same way with it.
        signature_header: The header with the signature, such as `X-Shopify-Hmac-Sha256`, `X-WC-Webhook-Signature` or `X-Hub-Signature-256`.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/incoming", locals())

    def delete(self, *, device: str, id: str, idempotency_key: str | None = None) -> Done:
        """Remove an incoming webhook. Its address stops working.

        device: The id of a device, or `default` for the only one there is.
        id: The id of the incoming webhook, from `incoming.list`.
        """
        return self._gateway.call("DELETE", "/v1/devices/{device}/incoming/{id}", locals())

    def get(self, *, device: str, id: str) -> Incoming:
        """Read one incoming webhook, with its newest 10 calls and the fields they brought.

        device: The id of a device, or `default` for the only one there is.
        id: The id of the incoming webhook, from `incoming.list`.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/incoming/{id}", locals())

    def list(self, *, device: str) -> List[Incoming]:
        """List the addresses that turn a call into a message.

        device: The id of a device, or `default` for the only one there is.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/incoming", locals())

    def renew(self, *, device: str, id: str, idempotency_key: str | None = None) -> Incoming:
        """Get a new address for an incoming webhook. The old one stops at once.

        device: The id of a device, or `default` for the only one there is.
        id: The id of the incoming webhook, from `incoming.list`.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/incoming/{id}/address", locals())

    def test(self, *, device: str, id: str, fields: Dict[str, Any], idempotency_key: str | None = None) -> IncomingTried:
        """Try an incoming webhook with fields of your choice. It sends a real message.

        device: The id of a device, or `default` for the only one there is.
        id: The id of the incoming webhook, from `incoming.list`.
        fields: What the other program would send, such as `{"phone": "447700900123", "id": 7}`.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/incoming/{id}/test", locals())

    def update(self, *, device: str, id: str, content: IncomingUpdateContentText | IncomingUpdateContentLink | IncomingUpdateContentImage | IncomingUpdateContentVideo | IncomingUpdateContentGif | IncomingUpdateContentVideoNote | IncomingUpdateContentVoice | IncomingUpdateContentAudio | IncomingUpdateContentDocument | IncomingUpdateContentSticker | IncomingUpdateContentLocation | IncomingUpdateContentLiveLocation | IncomingUpdateContentContacts | IncomingUpdateContentPoll | IncomingUpdateContentQuiz | IncomingUpdateContentEvent | IncomingUpdateContentList | IncomingUpdateContentButtons | IncomingUpdateContentCarousel | IncomingUpdateContentProduct | IncomingUpdateContentProducts | IncomingUpdateContentCatalog | IncomingUpdateContentOrder | IncomingUpdateContentBill | IncomingUpdateContentOrderStatus | IncomingUpdateContentInvoice | IncomingUpdateContentPaymentRequest | IncomingUpdateContentScheduledCall | IncomingUpdateContentChannelInvite | IncomingUpdateContentRaw | IncomingUpdateContentGroupInvite | IncomingUpdateContentChannelAdminInvite | IncomingUpdateContentAlbum | IncomingUpdateContentPhoneRequest | IncomingUpdateContentLocationRequest | IncomingUpdateContentTemplate | IncomingUpdateContentFlow | IncomingUpdateContentOther | IncomingUpdateContentUnreadable | IncomingUpdateContentChoice = UNSET, important: bool = UNSET, name: str | None = UNSET, once_by: str | None = UNSET, only_when: Dict[str, str] = UNSET, secret: str | None = UNSET, signature_header: str | None = UNSET, to: str = UNSET, idempotency_key: str | None = None) -> Incoming:
        """Change an incoming webhook. Its address stays, and only the fields you send change.

        device: The id of a device, or `default` for the only one there is.
        content: The message, with places in any of its texts.
        important: It cannot wait, such as a login code: it goes out at night too, and another way while the number is restricted.
        name: What you call it in lists.
        once_by: What tells one call from another, such as `{{id}}`. The same value sends once, as long as its message is kept.
        only_when: Sends only when each of these fields has this value, such as `{"status": "paid"}`.
        secret: Refuses every call that is not signed with it: HMAC-SHA256 of the body, in hex or base64. A secret that starts with `whsec_` or `v1,whsec_` needs no header, because Supabase, Clerk and others all sign the same way with it.
        signature_header: The header with the signature, such as `X-Shopify-Hmac-Sha256`, `X-WC-Webhook-Signature` or `X-Hub-Signature-256`.
        to: Who gets the message: a phone number, a group, or a place such as `{{customer.phone}}`. A place gives a phone number with its country code, and never a group.
        """
        return self._gateway.call("PATCH", "/v1/devices/{device}/incoming/{id}", locals())


class KeysApi(Methods):
    def change(self, *, id: str, addresses: List[str] | None = UNSET, devices: List[str] | None = UNSET, expires_at: int | None = UNSET, limits: KeysChangeLimits | None = UNSET, name: str | None = UNSET, permissions: List[Literal["read"] | Literal["send"] | Literal["manage"] | Literal["privacy"] | Literal["delete"] | Literal["session"] | Literal["admin"] | Literal["files"]] | None = UNSET, requests_per_minute: int | None = UNSET, idempotency_key: str | None = None) -> Key:
        """Change the name, permissions, devices, end, limits, addresses or pace of an API key. Its secret stays.

        id: The id of the key, from `keys.list`. It is not the key itself.
        addresses: An empty list means all addresses.
        devices: An empty list means all devices.
        expires_at: Unix time in seconds. 0 takes the end away.
        limits: An empty object takes the limits away.
        name: Everything that is left out stays as it is.
        permissions: What the key may do from now on.
        requests_per_minute: So many requests a minute at most. 0 takes the limit away.
        """
        return self._gateway.call("PATCH", "/v1/keys/{id}", locals())

    def create(self, *, name: str, permissions: List[Scope], addresses: List[str] = UNSET, devices: List[str] = UNSET, expires_at: int | None = UNSET, limits: Limits | None = UNSET, requests_per_minute: int | None = UNSET, idempotency_key: str | None = None) -> NewKey:
        """Create an API key with its own permissions and devices.

        name: What the key is for, so that you know it again.
        permissions: What the key may do. Give each key only what it needs.
        addresses: The only addresses it works from, such as `203.0.113.7` or `10.0.0.0/8`. All when left out.
        devices: The only devices this key may use. All devices when left out.
        expires_at: Unix time in seconds. The key never expires when left out.
        limits: For a script or an AI agent: whom it may write to, how much, when, and whether a person approves each message.
        requests_per_minute: So many requests a minute at most. The next one gets 429 and how long to wait. No limit when left out.
        """
        return self._gateway.call("POST", "/v1/keys", locals())

    def list(self) -> List[Key]:
        """List the API keys. Their secrets are not stored."""
        return self._gateway.call("GET", "/v1/keys", locals())

    def revoke(self, *, id: str, idempotency_key: str | None = None) -> Done:
        """Revoke an API key. It stops working at once.

        id: The id of the key, from `keys.list`. It is not the key itself.
        """
        return self._gateway.call("DELETE", "/v1/keys/{id}", locals())


class LabelsApi(Methods):
    def add(self, *, device: str, label: str, chat: str, idempotency_key: str | None = None) -> Done:
        """Put a label on a chat.

        device: The id of a device, or `default` for the only one there is.
        label: The id of the label, from `labels.list`.
        chat: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/labels/{label}/chats/{chat}", locals())

    def add_message(self, *, device: str, label: str, id: str, idempotency_key: str | None = None) -> Done:
        """Put a label on one message.

        device: The id of a device, or `default` for the only one there is.
        label: The id of the label, from `labels.list`.
        id: The id of the message, from the answer to sending it or from an event.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/labels/{label}/messages/{id}", locals())

    def delete(self, *, device: str, label: str, idempotency_key: str | None = None) -> Done:
        """Delete a label.

        device: The id of a device, or `default` for the only one there is.
        label: The id of the label, from `labels.list`.
        """
        return self._gateway.call("DELETE", "/v1/devices/{device}/labels/{label}", locals())

    def list(self, *, device: str) -> List[Label]:
        """List the labels and the chats that carry them.

        device: The id of a device, or `default` for the only one there is.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/labels", locals())

    def save(self, *, device: str, label: str, name: str, color: int | None = UNSET, idempotency_key: str | None = None) -> Done:
        """Create a label, or change the one with this id.

        device: The id of a device, or `default` for the only one there is.
        label: The id of the label, from `labels.list`.
        name: The name of the label.
        color: One of WhatsApp's 20 colours, 0 to 19. Left out, a label keeps the one it has.
        """
        return self._gateway.call("PUT", "/v1/devices/{device}/labels/{label}", locals())

    def take(self, *, device: str, label: str, chat: str, idempotency_key: str | None = None) -> Done:
        """Take a label off a chat.

        device: The id of a device, or `default` for the only one there is.
        label: The id of the label, from `labels.list`.
        chat: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        """
        return self._gateway.call("DELETE", "/v1/devices/{device}/labels/{label}/chats/{chat}", locals())

    def take_message(self, *, device: str, label: str, id: str, idempotency_key: str | None = None) -> Done:
        """Take a label off one message.

        device: The id of a device, or `default` for the only one there is.
        label: The id of the label, from `labels.list`.
        id: The id of the message, from the answer to sending it or from an event.
        """
        return self._gateway.call("DELETE", "/v1/devices/{device}/labels/{label}/messages/{id}", locals())


class MediaApi(Methods):
    def convert(self, *, file: Media, to: Fit, idempotency_key: str | None = None) -> Ready:
        """Make a file fit for WhatsApp without sending it, such as any sound into a voice message. `server.info` says whether sound and video work here."""
        return self._gateway.call("POST", "/v1/media/convert", locals())

    def delete(self, *, id: str, idempotency_key: str | None = None) -> Done:
        """Delete a stored file for good. The messages that hold it stay, without it.

        id: The id of the stored file, from `media.upload` or from a message.
        """
        return self._gateway.call("DELETE", "/v1/media/{id}", locals())

    def get(self, *, id: str) -> HTTPResponse:
        """Download a stored file.

        id: The id of the stored file, from `media.upload` or from a message.
        """
        return self._gateway.call("GET", "/v1/media/{id}", locals(), file=True)

    def upload(self, *, file: Media, idempotency_key: str | None = None) -> Stored:
        """Store a file once and use its id in later requests."""
        return self._gateway.call("POST", "/v1/media", locals())


class MessagesApi(Methods):
    def answer_event(self, *, device: str, id: str, answer: Literal["going", "not_going", "maybe"], guests: int | None = UNSET, idempotency_key: str | None = None) -> Sent:
        """Answer an invitation to an event.

        device: The id of a device, or `default` for the only one there is.
        id: The id of the message, from the answer to sending it or from an event.
        answer: Whether this number comes, does not, or may.
        guests: How many people come along, when the event allows that.
        """
        return self._gateway.call("PUT", "/v1/devices/{device}/messages/{id}/answer", locals())

    def answer_payment(self, *, device: str, id: str, answer: Literal["decline"] | Literal["cancel"], idempotency_key: str | None = None) -> Sent:
        """Say no to a request for money, or take back your own.

        device: The id of a device, or `default` for the only one there is.
        id: The id of the message, from the answer to sending it or from an event.
        answer: `decline` says no to somebody's request, `cancel` takes back your own.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/messages/{id}/payment-answer", locals())

    def approve(self, *, device: str, id: str, idempotency_key: str | None = None) -> Message:
        """Send a message that waits for a person.

        device: The id of a device, or `default` for the only one there is.
        id: The id of the message, from the answer to sending it or from an event.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/messages/{id}/approve", locals())

    def ask_again(self, *, device: str, id: str, idempotency_key: str | None = None) -> Done:
        """Ask your phone for a message that could not be read here. Its words take the place of the empty one when they come.

        device: The id of a device, or `default` for the only one there is.
        id: The id of the message, from the answer to sending it or from an event.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/messages/{id}/ask-again", locals())

    def call_off(self, *, device: str, id: str, idempotency_key: str | None = None) -> Sent:
        """Call off an event or a planned call that this number sent. Everybody in the chat sees it.

        device: The id of a device, or `default` for the only one there is.
        id: The id of the message, from the answer to sending it or from an event.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/messages/{id}/call-off", locals())

    def cancel(self, *, device: str, id: str, idempotency_key: str | None = None) -> Message:
        """Take back a message that is still waiting to be sent.

        device: The id of a device, or `default` for the only one there is.
        id: The id of the message, from the answer to sending it or from an event.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/messages/{id}/cancel", locals())

    def comment(self, *, device: str, id: str, text: str, idempotency_key: str | None = None) -> Sent:
        """Comment on a post in the announcement group of a community.

        device: The id of a device, or `default` for the only one there is.
        id: The id of the message, from the answer to sending it or from an event.
        text: The words above the buttons, the cards or the list.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/messages/{id}/comments", locals())

    def delete_for_me(self, *, device: str, id: str, keep_media: bool = UNSET, idempotency_key: str | None = None) -> Done:
        """Delete a message on the devices of this number only.

        device: The id of a device, or `default` for the only one there is.
        id: The id of the message, from the answer to sending it or from an event.
        keep_media: The files stay on the phone. Only the messages go.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/messages/{id}/delete-for-me", locals())

    def edit(self, *, device: str, id: str, text: str, mention_all: bool = UNSET, mentions: List[str] | None = UNSET, idempotency_key: str | None = None) -> Sent:
        """Change the text of a sent message. WhatsApp allows this for 15 minutes, and for 30 days in a channel.

        device: The id of a device, or `default` for the only one there is.
        id: The id of the message, from the answer to sending it or from an event.
        text: The new words. They replace the old ones.
        mention_all: Mention everyone in the group.
        mentions: People to mention, as in a new message. Left out, those of the message stay whose number is still in the text.
        """
        return self._gateway.call("PUT", "/v1/devices/{device}/messages/{id}", locals())

    def everywhere(self, *, before: int | None = UNSET, chat: str | None = UNSET, count: bool = UNSET, from_me: bool | None = UNSET, kinds: List[str] = UNSET, limit: int | None = UNSET, offset: int = UNSET, query: str | None = UNSET, sender: str | None = UNSET, since: int | None = UNSET, starred: bool = UNSET, state: Literal["failed", "queued", "sending", "accepted", "delivered", "read", None] = UNSET, until: int | None = UNSET, with_files: bool = UNSET, with_links: bool = UNSET) -> Found:
        """List or search the messages of all your devices at once, newest first.

        before: Continue from `next_before` of the page you have.
        chat: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        count: Also count all messages that fit.
        from_me: Only messages this number sent, or only messages it received.
        kinds: Only these kinds, such as `text`, `image`, `video`, `voice`, `document`, `location`, `contact` or `poll`.
        limit: 1 to 200, 50 when left out.
        offset: Skip this many. `before` is faster on long lists.
        query: Words in the text.
        sender: Only what this person wrote, in a group for example.
        since: Unix seconds.
        starred: Only starred messages.
        state: Only messages this number sent that got exactly this far.
        until: Unix seconds.
        with_files: Only pictures, videos, sounds, documents and stickers.
        with_links: Only messages with a link in them.
        """
        return self._gateway.call("GET", "/v1/messages", locals())

    def file(self, *, device: str, id: str) -> HTTPResponse:
        """Download the file of a message.

        device: The id of a device, or `default` for the only one there is.
        id: The id of the message, from the answer to sending it or from an event.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/messages/{id}/file", locals(), file=True)

    def file_link(self, *, device: str, id: str, minutes: int | None = UNSET, idempotency_key: str | None = None) -> FileLink:
        """Make a link to the file of a message that works for a while without a key.

        device: The id of a device, or `default` for the only one there is.
        id: The id of the message, from the answer to sending it or from an event.
        minutes: How long the link works: 1 to 10080, a day when left out.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/messages/{id}/file-link", locals())

    def forward(self, *, device: str, id: str, to: str, any_hour: bool = UNSET, metadata: Any = UNSET, wait_seconds: int = UNSET, idempotency_key: str | None = None) -> Message:
        """Forward a message with its files to another chat.

        device: The id of a device, or `default` for the only one there is.
        id: The id of the message, from the answer to sending it or from an event.
        to: Phone number with country code, a username such as `@demo`, or the address of a group or channel.
        any_hour: Do not wait for the sending hours of the device.
        metadata: Your own data about the new message.
        wait_seconds: Wait up to this many seconds for WhatsApp's answer.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/messages/{id}/forward", locals())

    def get(self, *, device: str, id: str) -> Message:
        """Read one message and how far it got.

        device: The id of a device, or `default` for the only one there is.
        id: The id of the message, from the answer to sending it or from an event.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/messages/{id}", locals())

    def list(self, *, device: str, before: int | None = UNSET, chat: str | None = UNSET, count: bool = UNSET, from_me: bool | None = UNSET, kinds: List[str] = UNSET, limit: int | None = UNSET, offset: int = UNSET, query: str | None = UNSET, sender: str | None = UNSET, since: int | None = UNSET, starred: bool = UNSET, state: Literal["failed", "queued", "sending", "accepted", "delivered", "read", None] = UNSET, until: int | None = UNSET, with_files: bool = UNSET, with_links: bool = UNSET) -> Found:
        """List messages, newest first, of one chat or of all, with filters and search.

        device: The id of a device, or `default` for the only one there is.
        before: Continue from `next_before` of the page you have.
        chat: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        count: Also count all messages that fit.
        from_me: Only messages this number sent, or only messages it received.
        kinds: Only these kinds, such as `text`, `image`, `video`, `voice`, `document`, `location`, `contact` or `poll`.
        limit: 1 to 200, 50 when left out.
        offset: Skip this many. `before` is faster on long lists.
        query: Words in the text.
        sender: Only what this person wrote, in a group for example.
        since: Unix seconds.
        starred: Only starred messages.
        state: Only messages this number sent that got exactly this far.
        until: Unix seconds.
        with_files: Only pictures, videos, sounds, documents and stickers.
        with_links: Only messages with a link in them.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/messages", locals())

    def new_id(self, *, device: str) -> NewId:
        """Make a message id before you send. Give it as `id` to a send operation, and your own records know the message first.

        device: The id of a device, or `default` for the only one there is.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/new-message-id", locals())

    def order(self, *, device: str, id: str) -> Order:
        """Read what somebody ordered with a message: each product with its price, and the sum.

        device: The id of a device, or `default` for the only one there is.
        id: The id of the message, from the answer to sending it or from an event.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/messages/{id}/order", locals())

    def pin(self, *, device: str, id: str, seconds: int | None = UNSET, idempotency_key: str | None = None) -> Sent:
        """Pin a message in its chat for everyone.

        device: The id of a device, or `default` for the only one there is.
        id: The id of the message, from the answer to sending it or from an event.
        seconds: 86400, 604800 or 2592000. One week when left out.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/messages/{id}/pin", locals())

    def plan_call(self, *, device: str, starts_at: int, title: str, to: Destination, any_hour: bool = UNSET, by_person: bool = UNSET, canceled: bool = UNSET, disappearing_seconds: int | None = UNSET, forwarded: bool = UNSET, id: str | None = UNSET, important: bool = UNSET, mention_all: bool = UNSET, mentions: List[Address] = UNSET, metadata: Any = UNSET, reply_to: str | None = UNSET, send_at: int | None = UNSET, typing_seconds: int | None = UNSET, video: bool = UNSET, wait_seconds: int = UNSET, idempotency_key: str | None = None) -> Message:
        """Plan a call that people can say yes to. `messages.call_off` takes it back.

        device: The id of a device, or `default` for the only one there is.
        starts_at: Unix time in seconds.
        title: A bold line above the text.
        to: Phone number with country code, a username such as `@demo`, or the address of a group or channel.
        any_hour: Send it at once, also outside the sending hours of this device. For a login code, for example.
        by_person: A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
        canceled: Set when it was called off, which `messages.call_off` does.
        disappearing_seconds: The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
        forwarded: Show the message as forwarded.
        id: Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
        important: This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
        mention_all: Mention everyone in the group without listing them.
        mentions: People to mention. Write `@` and their number in the text where the name should appear.
        metadata: Your own data about this message. It comes back with the message and in its webhooks.
        reply_to: The id of the message this one answers.
        send_at: Unix time in seconds to send the message at. It is sent at once when left out.
        typing_seconds: Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
        video: A call with pictures.
        wait_seconds: Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/messages/scheduled-call", locals())

    def played(self, *, device: str, id: str, idempotency_key: str | None = None) -> Done:
        """Tell the sender that a voice note was played.

        device: The id of a device, or `default` for the only one there is.
        id: The id of the message, from the answer to sending it or from an event.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/messages/{id}/played", locals())

    def practice(self, *, device: str, content: Content, from_: Address, at: int | None = UNSET, group: Address | None = UNSET, id: str | None = UNSET, name: str | None = UNSET, reply_to: str | None = UNSET, idempotency_key: str | None = None) -> RelayTaken:
        """Write to a practice number as one of its people, to try your webhook or bot without a phone. Real numbers refuse it.

        device: The id of a device, or `default` for the only one there is.
        content: What it says, in the form that messages have everywhere here, such as `{"type": "text", "text": "Hi"}`.
        from_: Who wrote it: a phone number with country code.
        at: When it was written, in unix seconds. Now when left out.
        group: The address of the group it was written in. Left out for a message to this device alone.
        id: Your own id of the message, up to 128 characters. The same id is taken once, so you can safely send it again.
        name: The name of the person who wrote it.
        reply_to: The id of the message it answers.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/messages/practice", locals())

    def press(self, *, device: str, id: str, option: str, wait_seconds: int = UNSET, idempotency_key: str | None = None) -> Message:
        """Press a button or choose a row in a message that came in, as a person would.

        device: The id of a device, or `default` for the only one there is.
        id: The id of the message, from the answer to sending it or from an event.
        option: The id or the text of the button or the row.
        wait_seconds: Wait up to this many seconds for WhatsApp's answer.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/messages/{id}/press", locals())

    def raw(self, *, device: str, id: str) -> Whole:
        """Read a message in WhatsApp's own form, with everything in it that no other field shows.

        device: The id of a device, or `default` for the only one there is.
        id: The id of the message, from the answer to sending it or from an event.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/messages/{id}/raw", locals())

    def react(self, *, device: str, id: str, emoji: str, idempotency_key: str | None = None) -> Sent:
        """React to a message with an emoji.

        device: The id of a device, or `default` for the only one there is.
        id: The id of the message, from the answer to sending it or from an event.
        emoji: One emoji. Empty takes your reaction back.
        """
        return self._gateway.call("PUT", "/v1/devices/{device}/messages/{id}/reaction", locals())

    def reactions(self, *, device: str, id: str) -> List[Reaction]:
        """List who reacted to a message and with what.

        device: The id of a device, or `default` for the only one there is.
        id: The id of the message, from the answer to sending it or from an event.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/messages/{id}/reactions", locals())

    def read(self, *, device: str, id: str, idempotency_key: str | None = None) -> Done:
        """Send the read receipt of a received message.

        device: The id of a device, or `default` for the only one there is.
        id: The id of the message, from the answer to sending it or from an event.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/messages/{id}/read", locals())

    def receipts(self, *, device: str, id: str) -> Readers:
        """List who got, read and played a sent message, with the times. For a status these are its viewers.

        device: The id of a device, or `default` for the only one there is.
        id: The id of the message, from the answer to sending it or from an event.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/messages/{id}/receipts", locals())

    def refuse(self, *, device: str, id: str, reason: str | None = UNSET, idempotency_key: str | None = None) -> Message:
        """End a message that waits for a person, so that it is never sent.

        device: The id of a device, or `default` for the only one there is.
        id: The id of the message, from the answer to sending it or from an event.
        reason: For whoever wrote it. The answer of the API and the webhook carry it.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/messages/{id}/refuse", locals())

    def report(self, *, device: str, id: str, idempotency_key: str | None = None) -> Done:
        """Report one message or status to WhatsApp. `groups.report` tells the admins of a group instead.

        device: The id of a device, or `default` for the only one there is.
        id: The id of the message, from the answer to sending it or from an event.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/messages/{id}/report", locals())

    def request_location(self, *, device: str, text: str, to: Destination, any_hour: bool = UNSET, by_person: bool = UNSET, disappearing_seconds: int | None = UNSET, footer: str | None = UNSET, forwarded: bool = UNSET, id: str | None = UNSET, important: bool = UNSET, mention_all: bool = UNSET, mentions: List[Address] = UNSET, metadata: Any = UNSET, reply_to: str | None = UNSET, send_at: int | None = UNSET, typing_seconds: int | None = UNSET, wait_seconds: int = UNSET, idempotency_key: str | None = None) -> Message:
        """Ask where somebody is, with a button that sends their location.

        device: The id of a device, or `default` for the only one there is.
        text: The words above the button that shares a place.
        to: Phone number with country code, a username such as `@demo`, or the address of a group or channel.
        any_hour: Send it at once, also outside the sending hours of this device. For a login code, for example.
        by_person: A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
        disappearing_seconds: The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
        footer: A small grey line at the end.
        forwarded: Show the message as forwarded.
        id: Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
        important: This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
        mention_all: Mention everyone in the group without listing them.
        mentions: People to mention. Write `@` and their number in the text where the name should appear.
        metadata: Your own data about this message. It comes back with the message and in its webhooks.
        reply_to: The id of the message this one answers.
        send_at: Unix time in seconds to send the message at. It is sent at once when left out.
        typing_seconds: Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
        wait_seconds: Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/messages/location-request", locals())

    def request_payment(self, *, device: str, amount: float, currency: str, to: Destination, any_hour: bool = UNSET, by_person: bool = UNSET, disappearing_seconds: int | None = UNSET, expires_at: int | None = UNSET, forwarded: bool = UNSET, id: str | None = UNSET, important: bool = UNSET, mention_all: bool = UNSET, mentions: List[Address] = UNSET, metadata: Any = UNSET, note: str | None = UNSET, reply_to: str | None = UNSET, send_at: int | None = UNSET, typing_seconds: int | None = UNSET, wait_seconds: int = UNSET, idempotency_key: str | None = None) -> Message:
        """Ask for money with WhatsApp's own payment request, in countries where WhatsApp can pay.

        device: The id of a device, or `default` for the only one there is.
        amount: How much, in the currency, such as `125000` or `9.95`.
        currency: Three letters, such as `INR`.
        to: Phone number with country code, a username such as `@demo`, or the address of a group or channel.
        any_hour: Send it at once, also outside the sending hours of this device. For a login code, for example.
        by_person: A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
        disappearing_seconds: The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
        expires_at: Unix time in seconds.
        forwarded: Show the message as forwarded.
        id: Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
        important: This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
        mention_all: Mention everyone in the group without listing them.
        mentions: People to mention. Write `@` and their number in the text where the name should appear.
        metadata: Your own data about this message. It comes back with the message and in its webhooks.
        note: A line that goes with it.
        reply_to: The id of the message this one answers.
        send_at: Unix time in seconds to send the message at. It is sent at once when left out.
        typing_seconds: Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
        wait_seconds: Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/messages/payment-request", locals())

    def request_phone(self, *, device: str, to: Destination, any_hour: bool = UNSET, by_person: bool = UNSET, disappearing_seconds: int | None = UNSET, forwarded: bool = UNSET, id: str | None = UNSET, important: bool = UNSET, mention_all: bool = UNSET, mentions: List[Address] = UNSET, metadata: Any = UNSET, reply_to: str | None = UNSET, send_at: int | None = UNSET, typing_seconds: int | None = UNSET, wait_seconds: int = UNSET, idempotency_key: str | None = None) -> Message:
        """Ask a person who hides their number to share it.

        device: The id of a device, or `default` for the only one there is.
        to: Phone number with country code, a username such as `@demo`, or the address of a group or channel.
        any_hour: Send it at once, also outside the sending hours of this device. For a login code, for example.
        by_person: A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
        disappearing_seconds: The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
        forwarded: Show the message as forwarded.
        id: Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
        important: This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
        mention_all: Mention everyone in the group without listing them.
        mentions: People to mention. Write `@` and their number in the text where the name should appear.
        metadata: Your own data about this message. It comes back with the message and in its webhooks.
        reply_to: The id of the message this one answers.
        send_at: Unix time in seconds to send the message at. It is sent at once when left out.
        typing_seconds: Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
        wait_seconds: Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/messages/phone-request", locals())

    def revoke(self, *, device: str, id: str, idempotency_key: str | None = None) -> Sent:
        """Delete a message for everyone. Group admins can delete messages of others.

        device: The id of a device, or `default` for the only one there is.
        id: The id of the message, from the answer to sending it or from an event.
        """
        return self._gateway.call("DELETE", "/v1/devices/{device}/messages/{id}", locals())

    def search(self, *, device: str, query: str, before: int | None = UNSET, chat: str | None = UNSET, limit: int | None = UNSET) -> Hits:
        """Find messages by their words, in one chat or in all.

        device: The id of a device, or `default` for the only one there is.
        query: Words from the message. The beginning of a word is enough.
        before: Continue from `next_before` of the page you have.
        chat: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        limit: 1 to 200, 50 when left out.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/messages/search", locals())

    def send(self, message: SendAny, *, device: str, idempotency_key: str | None = None) -> Message:
        """Send a message of any kind. `type` says which one.

        device: The id of a device, or `default` for the only one there is.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/messages", {**message, "device": device, "idempotency_key": idempotency_key})

    def send_album(self, *, device: str, items: List[AlbumItem], to: Destination, any_hour: bool = UNSET, by_person: bool = UNSET, disappearing_seconds: int | None = UNSET, forwarded: bool = UNSET, id: str | None = UNSET, important: bool = UNSET, mention_all: bool = UNSET, mentions: List[Address] = UNSET, metadata: Any = UNSET, reply_to: str | None = UNSET, send_at: int | None = UNSET, typing_seconds: int | None = UNSET, wait_seconds: int = UNSET, idempotency_key: str | None = None) -> Message:
        """Send several images and videos as one album.

        device: The id of a device, or `default` for the only one there is.
        items: 2 to 30 images or videos.
        to: Phone number with country code, a username such as `@demo`, or the address of a group or channel.
        any_hour: Send it at once, also outside the sending hours of this device. For a login code, for example.
        by_person: A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
        disappearing_seconds: The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
        forwarded: Show the message as forwarded.
        id: Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
        important: This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
        mention_all: Mention everyone in the group without listing them.
        mentions: People to mention. Write `@` and their number in the text where the name should appear.
        metadata: Your own data about this message. It comes back with the message and in its webhooks.
        reply_to: The id of the message this one answers.
        send_at: Unix time in seconds to send the message at. It is sent at once when left out.
        typing_seconds: Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
        wait_seconds: Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/messages/album", locals())

    def send_audio(self, *, device: str, file: Media, to: Destination, any_hour: bool = UNSET, by_person: bool = UNSET, disappearing_seconds: int | None = UNSET, forwarded: bool = UNSET, id: str | None = UNSET, important: bool = UNSET, mention_all: bool = UNSET, mentions: List[Address] = UNSET, metadata: Any = UNSET, reply_to: str | None = UNSET, send_at: int | None = UNSET, typing_seconds: int | None = UNSET, wait_seconds: int = UNSET, idempotency_key: str | None = None) -> Message:
        """Send an audio file.

        device: The id of a device, or `default` for the only one there is.
        to: Phone number with country code, a username such as `@demo`, or the address of a group or channel.
        any_hour: Send it at once, also outside the sending hours of this device. For a login code, for example.
        by_person: A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
        disappearing_seconds: The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
        forwarded: Show the message as forwarded.
        id: Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
        important: This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
        mention_all: Mention everyone in the group without listing them.
        mentions: People to mention. Write `@` and their number in the text where the name should appear.
        metadata: Your own data about this message. It comes back with the message and in its webhooks.
        reply_to: The id of the message this one answers.
        send_at: Unix time in seconds to send the message at. It is sent at once when left out.
        typing_seconds: Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
        wait_seconds: Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/messages/audio", locals())

    def send_bill(self, *, device: str, bill: Bill, text: str, to: Destination, any_hour: bool = UNSET, by_person: bool = UNSET, disappearing_seconds: int | None = UNSET, file: Media | None = UNSET, footer: str | None = UNSET, forwarded: bool = UNSET, id: str | None = UNSET, important: bool = UNSET, mention_all: bool = UNSET, mentions: List[Address] = UNSET, metadata: Any = UNSET, reply_to: str | None = UNSET, send_at: int | None = UNSET, typing_seconds: int | None = UNSET, wait_seconds: int = UNSET, idempotency_key: str | None = None) -> Message:
        """Send a bill with its products, the total, and how to pay it.

        device: The id of a device, or `default` for the only one there is.
        bill: What is bought, what it costs and how it can be paid.
        text: The words above the buttons, the cards or the list.
        to: Phone number with country code, a username such as `@demo`, or the address of a group or channel.
        any_hour: Send it at once, also outside the sending hours of this device. For a login code, for example.
        by_person: A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
        disappearing_seconds: The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
        file: An image above it.
        footer: A small grey line at the end.
        forwarded: Show the message as forwarded.
        id: Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
        important: This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
        mention_all: Mention everyone in the group without listing them.
        mentions: People to mention. Write `@` and their number in the text where the name should appear.
        metadata: Your own data about this message. It comes back with the message and in its webhooks.
        reply_to: The id of the message this one answers.
        send_at: Unix time in seconds to send the message at. It is sent at once when left out.
        typing_seconds: Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
        wait_seconds: Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/messages/bill", locals())

    def send_buttons(self, *, device: str, buttons: List[Button], text: str, to: Destination, any_hour: bool = UNSET, by_person: bool = UNSET, disappearing_seconds: int | None = UNSET, file: Media | None = UNSET, footer: str | None = UNSET, forwarded: bool = UNSET, id: str | None = UNSET, important: bool = UNSET, mention_all: bool = UNSET, mentions: List[Address] = UNSET, metadata: Any = UNSET, reply_to: str | None = UNSET, send_at: int | None = UNSET, title: str | None = UNSET, typing_seconds: int | None = UNSET, wait_seconds: int = UNSET, idempotency_key: str | None = None) -> Message:
        """Send a text with buttons, and an image or video above it if you like.

        device: The id of a device, or `default` for the only one there is.
        buttons: 1 to 10 buttons: a reply, a link, a call or a code to copy.
        text: The words above the buttons, the cards or the list.
        to: Phone number with country code, a username such as `@demo`, or the address of a group or channel.
        any_hour: Send it at once, also outside the sending hours of this device. For a login code, for example.
        by_person: A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
        disappearing_seconds: The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
        footer: A small grey line at the end.
        forwarded: Show the message as forwarded.
        id: Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
        important: This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
        mention_all: Mention everyone in the group without listing them.
        mentions: People to mention. Write `@` and their number in the text where the name should appear.
        metadata: Your own data about this message. It comes back with the message and in its webhooks.
        reply_to: The id of the message this one answers.
        send_at: Unix time in seconds to send the message at. It is sent at once when left out.
        title: A bold line above the text.
        typing_seconds: Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
        wait_seconds: Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/messages/buttons", locals())

    def send_carousel(self, *, device: str, cards: List[Card], text: str, to: Destination, any_hour: bool = UNSET, by_person: bool = UNSET, disappearing_seconds: int | None = UNSET, footer: str | None = UNSET, forwarded: bool = UNSET, id: str | None = UNSET, important: bool = UNSET, mention_all: bool = UNSET, mentions: List[Address] = UNSET, metadata: Any = UNSET, reply_to: str | None = UNSET, send_at: int | None = UNSET, typing_seconds: int | None = UNSET, wait_seconds: int = UNSET, idempotency_key: str | None = None) -> Message:
        """Send cards that people swipe through.

        device: The id of a device, or `default` for the only one there is.
        cards: 2 to 10 cards.
        text: The words above the buttons, the cards or the list.
        to: Phone number with country code, a username such as `@demo`, or the address of a group or channel.
        any_hour: Send it at once, also outside the sending hours of this device. For a login code, for example.
        by_person: A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
        disappearing_seconds: The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
        footer: A small grey line at the end.
        forwarded: Show the message as forwarded.
        id: Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
        important: This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
        mention_all: Mention everyone in the group without listing them.
        mentions: People to mention. Write `@` and their number in the text where the name should appear.
        metadata: Your own data about this message. It comes back with the message and in its webhooks.
        reply_to: The id of the message this one answers.
        send_at: Unix time in seconds to send the message at. It is sent at once when left out.
        typing_seconds: Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
        wait_seconds: Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/messages/carousel", locals())

    def send_catalog(self, *, device: str, owner: Address, title: str, to: Destination, any_hour: bool = UNSET, by_person: bool = UNSET, description: str | None = UNSET, disappearing_seconds: int | None = UNSET, file: Media | None = UNSET, footer: str | None = UNSET, forwarded: bool = UNSET, id: str | None = UNSET, important: bool = UNSET, mention_all: bool = UNSET, mentions: List[Address] = UNSET, metadata: Any = UNSET, reply_to: str | None = UNSET, send_at: int | None = UNSET, text: str | None = UNSET, typing_seconds: int | None = UNSET, wait_seconds: int = UNSET, idempotency_key: str | None = None) -> Message:
        """Send the whole catalog of a business.

        device: The id of a device, or `default` for the only one there is.
        owner: The business that owns the catalog.
        title: A bold line above the text.
        to: Phone number with country code, a username such as `@demo`, or the address of a group or channel.
        any_hour: Send it at once, also outside the sending hours of this device. For a login code, for example.
        by_person: A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
        description: The line under the name of the catalog.
        disappearing_seconds: The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
        footer: A small grey line at the end.
        forwarded: Show the message as forwarded.
        id: Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
        important: This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
        mention_all: Mention everyone in the group without listing them.
        mentions: People to mention. Write `@` and their number in the text where the name should appear.
        metadata: Your own data about this message. It comes back with the message and in its webhooks.
        reply_to: The id of the message this one answers.
        send_at: Unix time in seconds to send the message at. It is sent at once when left out.
        text: The words above the buttons, the cards or the list.
        typing_seconds: Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
        wait_seconds: Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/messages/catalog", locals())

    def send_channel_admin_invite(self, *, device: str, channel: Address, name: str, to: Destination, any_hour: bool = UNSET, by_person: bool = UNSET, caption: str | None = UNSET, disappearing_seconds: int | None = UNSET, expires_at: int | None = UNSET, forwarded: bool = UNSET, id: str | None = UNSET, important: bool = UNSET, mention_all: bool = UNSET, mentions: List[Address] = UNSET, metadata: Any = UNSET, reply_to: str | None = UNSET, send_at: int | None = UNSET, typing_seconds: int | None = UNSET, wait_seconds: int = UNSET, idempotency_key: str | None = None) -> Message:
        """Send somebody the invitation to run a channel with you, made by `channels.invite_admin`.

        device: The id of a device, or `default` for the only one there is.
        name: The name of the channel, shown on the invitation.
        to: Phone number with country code, a username such as `@demo`, or the address of a group or channel.
        any_hour: Send it at once, also outside the sending hours of this device. For a login code, for example.
        by_person: A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
        caption: The words under the invitation.
        disappearing_seconds: The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
        expires_at: When the invitation ends, in Unix seconds.
        forwarded: Show the message as forwarded.
        id: Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
        important: This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
        mention_all: Mention everyone in the group without listing them.
        mentions: People to mention. Write `@` and their number in the text where the name should appear.
        metadata: Your own data about this message. It comes back with the message and in its webhooks.
        reply_to: The id of the message this one answers.
        send_at: Unix time in seconds to send the message at. It is sent at once when left out.
        typing_seconds: Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
        wait_seconds: Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/messages/channel-admin-invite", locals())

    def send_channel_invite(self, *, device: str, channel: Address, name: str, to: Destination, any_hour: bool = UNSET, by_person: bool = UNSET, caption: str | None = UNSET, disappearing_seconds: int | None = UNSET, forwarded: bool = UNSET, id: str | None = UNSET, important: bool = UNSET, mention_all: bool = UNSET, mentions: List[Address] = UNSET, metadata: Any = UNSET, picture: Media | None = UNSET, reply_to: str | None = UNSET, send_at: int | None = UNSET, typing_seconds: int | None = UNSET, wait_seconds: int = UNSET, idempotency_key: str | None = None) -> Message:
        """Send a card that invites people to follow a channel.

        device: The id of a device, or `default` for the only one there is.
        name: The name of the channel, as the invitation shows it.
        to: Phone number with country code, a username such as `@demo`, or the address of a group or channel.
        any_hour: Send it at once, also outside the sending hours of this device. For a login code, for example.
        by_person: A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
        caption: The words under the file. The marks for bold and italic work here too.
        disappearing_seconds: The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
        forwarded: Show the message as forwarded.
        id: Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
        important: This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
        mention_all: Mention everyone in the group without listing them.
        mentions: People to mention. Write `@` and their number in the text where the name should appear.
        metadata: Your own data about this message. It comes back with the message and in its webhooks.
        picture: The picture on the card.
        reply_to: The id of the message this one answers.
        send_at: Unix time in seconds to send the message at. It is sent at once when left out.
        typing_seconds: Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
        wait_seconds: Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/messages/channel-invite", locals())

    def send_contacts(self, *, device: str, contacts: List[ContactCard], to: Destination, any_hour: bool = UNSET, by_person: bool = UNSET, disappearing_seconds: int | None = UNSET, forwarded: bool = UNSET, id: str | None = UNSET, important: bool = UNSET, mention_all: bool = UNSET, mentions: List[Address] = UNSET, metadata: Any = UNSET, reply_to: str | None = UNSET, send_at: int | None = UNSET, typing_seconds: int | None = UNSET, wait_seconds: int = UNSET, idempotency_key: str | None = None) -> Message:
        """Send one or more contacts.

        device: The id of a device, or `default` for the only one there is.
        contacts: 1 to 100 people whose cards you send.
        to: Phone number with country code, a username such as `@demo`, or the address of a group or channel.
        any_hour: Send it at once, also outside the sending hours of this device. For a login code, for example.
        by_person: A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
        disappearing_seconds: The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
        forwarded: Show the message as forwarded.
        id: Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
        important: This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
        mention_all: Mention everyone in the group without listing them.
        mentions: People to mention. Write `@` and their number in the text where the name should appear.
        metadata: Your own data about this message. It comes back with the message and in its webhooks.
        reply_to: The id of the message this one answers.
        send_at: Unix time in seconds to send the message at. It is sent at once when left out.
        typing_seconds: Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
        wait_seconds: Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/messages/contacts", locals())

    def send_document(self, *, device: str, file: Media, to: Destination, any_hour: bool = UNSET, by_person: bool = UNSET, caption: str | None = UNSET, disappearing_seconds: int | None = UNSET, forwarded: bool = UNSET, id: str | None = UNSET, important: bool = UNSET, mention_all: bool = UNSET, mentions: List[Address] = UNSET, metadata: Any = UNSET, reply_to: str | None = UNSET, send_at: int | None = UNSET, typing_seconds: int | None = UNSET, wait_seconds: int = UNSET, idempotency_key: str | None = None) -> Message:
        """Send any file as a document.

        device: The id of a device, or `default` for the only one there is.
        to: Phone number with country code, a username such as `@demo`, or the address of a group or channel.
        any_hour: Send it at once, also outside the sending hours of this device. For a login code, for example.
        by_person: A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
        caption: The words under the file. The marks for bold and italic work here too.
        disappearing_seconds: The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
        forwarded: Show the message as forwarded.
        id: Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
        important: This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
        mention_all: Mention everyone in the group without listing them.
        mentions: People to mention. Write `@` and their number in the text where the name should appear.
        metadata: Your own data about this message. It comes back with the message and in its webhooks.
        reply_to: The id of the message this one answers.
        send_at: Unix time in seconds to send the message at. It is sent at once when left out.
        typing_seconds: Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
        wait_seconds: Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/messages/document", locals())

    def send_event(self, *, device: str, name: str, starts_at: int, to: Destination, any_hour: bool = UNSET, by_person: bool = UNSET, canceled: bool = UNSET, description: str | None = UNSET, disappearing_seconds: int | None = UNSET, ends_at: int | None = UNSET, extra_guests: bool = UNSET, forwarded: bool = UNSET, id: str | None = UNSET, important: bool = UNSET, join_link: str | None = UNSET, mention_all: bool = UNSET, mentions: List[Address] = UNSET, metadata: Any = UNSET, place: Place | None = UNSET, reply_to: str | None = UNSET, send_at: int | None = UNSET, typing_seconds: int | None = UNSET, wait_seconds: int = UNSET, idempotency_key: str | None = None) -> Message:
        """Send an event that people can answer.

        device: The id of a device, or `default` for the only one there is.
        name: What the event is called.
        starts_at: Unix time in seconds.
        to: Phone number with country code, a username such as `@demo`, or the address of a group or channel.
        any_hour: Send it at once, also outside the sending hours of this device. For a login code, for example.
        by_person: A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
        canceled: Set when it was called off, which `messages.call_off` does.
        description: More about the event.
        disappearing_seconds: The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
        ends_at: When the event ends, in Unix seconds.
        extra_guests: Let people bring guests.
        forwarded: Show the message as forwarded.
        id: Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
        important: This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
        join_link: Where people join. A link of `calls.link` opens a WhatsApp call.
        mention_all: Mention everyone in the group without listing them.
        mentions: People to mention. Write `@` and their number in the text where the name should appear.
        metadata: Your own data about this message. It comes back with the message and in its webhooks.
        place: Where it is.
        reply_to: The id of the message this one answers.
        send_at: Unix time in seconds to send the message at. It is sent at once when left out.
        typing_seconds: Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
        wait_seconds: Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/messages/event", locals())

    def send_flow(self, *, device: str, button: str, flow: str, text: str, to: Destination, any_hour: bool = UNSET, by_person: bool = UNSET, data: Any = UNSET, disappearing_seconds: int | None = UNSET, draft: bool = UNSET, footer: str | None = UNSET, forwarded: bool = UNSET, id: str | None = UNSET, important: bool = UNSET, mention_all: bool = UNSET, mentions: List[Address] = UNSET, metadata: Any = UNSET, reply_to: str | None = UNSET, screen: str | None = UNSET, send_at: int | None = UNSET, title: str | None = UNSET, token: str | None = UNSET, typing_seconds: int | None = UNSET, wait_seconds: int = UNSET, idempotency_key: str | None = None) -> Message:
        """Send a form of several screens (a WhatsApp Flow) with a button that opens it. Only a number on the official API can.

        device: The id of a device, or `default` for the only one there is.
        button: The text on the button that opens the form.
        flow: The id of the flow, or its name.
        text: The words above the buttons, the cards or the list.
        to: Phone number with country code, a username such as `@demo`, or the address of a group or channel.
        any_hour: Send it at once, also outside the sending hours of this device. For a login code, for example.
        by_person: A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
        data: What the first screen gets to show.
        disappearing_seconds: The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
        draft: Send a flow that is not published yet, to try it.
        footer: A small grey line at the end.
        forwarded: Show the message as forwarded.
        id: Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
        important: This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
        mention_all: Mention everyone in the group without listing them.
        mentions: People to mention. Write `@` and their number in the text where the name should appear.
        metadata: Your own data about this message. It comes back with the message and in its webhooks.
        reply_to: The id of the message this one answers.
        screen: The first screen. Without it, the endpoint of the flow is asked.
        send_at: Unix time in seconds to send the message at. It is sent at once when left out.
        title: A bold line above the text.
        token: Your own word for this one form. It comes back with the answers.
        typing_seconds: Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
        wait_seconds: Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/messages/flow", locals())

    def send_gif(self, *, device: str, file: Media, to: Destination, any_hour: bool = UNSET, by_person: bool = UNSET, caption: str | None = UNSET, disappearing_seconds: int | None = UNSET, forwarded: bool = UNSET, id: str | None = UNSET, important: bool = UNSET, mention_all: bool = UNSET, mentions: List[Address] = UNSET, metadata: Any = UNSET, reply_to: str | None = UNSET, send_at: int | None = UNSET, typing_seconds: int | None = UNSET, wait_seconds: int = UNSET, idempotency_key: str | None = None) -> Message:
        """Send a short clip that plays in a loop without sound. GIF files are converted.

        device: The id of a device, or `default` for the only one there is.
        to: Phone number with country code, a username such as `@demo`, or the address of a group or channel.
        any_hour: Send it at once, also outside the sending hours of this device. For a login code, for example.
        by_person: A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
        caption: The words under the file. The marks for bold and italic work here too.
        disappearing_seconds: The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
        forwarded: Show the message as forwarded.
        id: Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
        important: This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
        mention_all: Mention everyone in the group without listing them.
        mentions: People to mention. Write `@` and their number in the text where the name should appear.
        metadata: Your own data about this message. It comes back with the message and in its webhooks.
        reply_to: The id of the message this one answers.
        send_at: Unix time in seconds to send the message at. It is sent at once when left out.
        typing_seconds: Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
        wait_seconds: Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/messages/gif", locals())

    def send_group_invite(self, *, device: str, code: str, group: Address, name: str, to: Destination, any_hour: bool = UNSET, by_person: bool = UNSET, caption: str | None = UNSET, disappearing_seconds: int | None = UNSET, expires_at: int | None = UNSET, forwarded: bool = UNSET, id: str | None = UNSET, important: bool = UNSET, mention_all: bool = UNSET, mentions: List[Address] = UNSET, metadata: Any = UNSET, reply_to: str | None = UNSET, send_at: int | None = UNSET, typing_seconds: int | None = UNSET, wait_seconds: int = UNSET, idempotency_key: str | None = None) -> Message:
        """Send a private invitation to a group.

        device: The id of a device, or `default` for the only one there is.
        code: The code at the end of the invite link, or the one a group operation returned for this person.
        name: The name of the group, shown on the invitation.
        to: Phone number with country code, a username such as `@demo`, or the address of a group or channel.
        any_hour: Send it at once, also outside the sending hours of this device. For a login code, for example.
        by_person: A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
        caption: The words under the invitation.
        disappearing_seconds: The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
        expires_at: When the invitation ends, in Unix seconds.
        forwarded: Show the message as forwarded.
        id: Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
        important: This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
        mention_all: Mention everyone in the group without listing them.
        mentions: People to mention. Write `@` and their number in the text where the name should appear.
        metadata: Your own data about this message. It comes back with the message and in its webhooks.
        reply_to: The id of the message this one answers.
        send_at: Unix time in seconds to send the message at. It is sent at once when left out.
        typing_seconds: Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
        wait_seconds: Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/messages/group-invite", locals())

    def send_image(self, *, device: str, file: Media, to: Destination, any_hour: bool = UNSET, by_person: bool = UNSET, caption: str | None = UNSET, compress: bool = UNSET, disappearing_seconds: int | None = UNSET, forwarded: bool = UNSET, id: str | None = UNSET, important: bool = UNSET, mention_all: bool = UNSET, mentions: List[Address] = UNSET, metadata: Any = UNSET, reply_to: str | None = UNSET, send_at: int | None = UNSET, typing_seconds: int | None = UNSET, view_once: bool = UNSET, wait_seconds: int = UNSET, idempotency_key: str | None = None) -> Message:
        """Send an image.

        device: The id of a device, or `default` for the only one there is.
        to: Phone number with country code, a username such as `@demo`, or the address of a group or channel.
        any_hour: Send it at once, also outside the sending hours of this device. For a login code, for example.
        by_person: A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
        caption: The words under the file. The marks for bold and italic work here too.
        compress: Shrink it to 1600 pixels first, like the phone app does.
        disappearing_seconds: The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
        forwarded: Show the message as forwarded.
        id: Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
        important: This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
        mention_all: Mention everyone in the group without listing them.
        mentions: People to mention. Write `@` and their number in the text where the name should appear.
        metadata: Your own data about this message. It comes back with the message and in its webhooks.
        reply_to: The id of the message this one answers.
        send_at: Unix time in seconds to send the message at. It is sent at once when left out.
        typing_seconds: Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
        view_once: It opens once and is gone.
        wait_seconds: Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/messages/image", locals())

    def send_invoice(self, *, device: str, file: Media, to: Destination, any_hour: bool = UNSET, by_person: bool = UNSET, disappearing_seconds: int | None = UNSET, forwarded: bool = UNSET, id: str | None = UNSET, important: bool = UNSET, mention_all: bool = UNSET, mentions: List[Address] = UNSET, metadata: Any = UNSET, note: str | None = UNSET, reply_to: str | None = UNSET, send_at: int | None = UNSET, token: str | None = UNSET, typing_seconds: int | None = UNSET, wait_seconds: int = UNSET, idempotency_key: str | None = None) -> Message:
        """Send an invoice: an image or a PDF with a note, which phones show as a payment.

        device: The id of a device, or `default` for the only one there is.
        to: Phone number with country code, a username such as `@demo`, or the address of a group or channel.
        any_hour: Send it at once, also outside the sending hours of this device. For a login code, for example.
        by_person: A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
        disappearing_seconds: The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
        forwarded: Show the message as forwarded.
        id: Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
        important: This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
        mention_all: Mention everyone in the group without listing them.
        mentions: People to mention. Write `@` and their number in the text where the name should appear.
        metadata: Your own data about this message. It comes back with the message and in its webhooks.
        note: A line that goes with it.
        reply_to: The id of the message this one answers.
        send_at: Unix time in seconds to send the message at. It is sent at once when left out.
        token: Your own number of the invoice.
        typing_seconds: Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
        wait_seconds: Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/messages/invoice", locals())

    def send_link(self, *, device: str, to: Destination, url: str, any_hour: bool = UNSET, by_person: bool = UNSET, description: str | None = UNSET, disappearing_seconds: int | None = UNSET, forwarded: bool = UNSET, id: str | None = UNSET, important: bool = UNSET, mention_all: bool = UNSET, mentions: List[Address] = UNSET, metadata: Any = UNSET, picture: Media | None = UNSET, reply_to: str | None = UNSET, send_at: int | None = UNSET, text: str | None = UNSET, title: str | None = UNSET, typing_seconds: int | None = UNSET, wait_seconds: int = UNSET, idempotency_key: str | None = None) -> Message:
        """Send a link with a preview. What you leave out is read from the page.

        device: The id of a device, or `default` for the only one there is.
        to: Phone number with country code, a username such as `@demo`, or the address of a group or channel.
        url: The address, with `https://`.
        any_hour: Send it at once, also outside the sending hours of this device. For a login code, for example.
        by_person: A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
        description: The line under the title of the preview.
        disappearing_seconds: The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
        forwarded: Show the message as forwarded.
        id: Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
        important: This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
        mention_all: Mention everyone in the group without listing them.
        mentions: People to mention. Write `@` and their number in the text where the name should appear.
        metadata: Your own data about this message. It comes back with the message and in its webhooks.
        reply_to: The id of the message this one answers.
        send_at: Unix time in seconds to send the message at. It is sent at once when left out.
        text: Text above the link.
        title: The title of the preview. Without it the page is asked for one.
        typing_seconds: Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
        wait_seconds: Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/messages/link", locals())

    def send_list(self, *, device: str, button: str, sections: List[ListSection], text: str, to: Destination, any_hour: bool = UNSET, by_person: bool = UNSET, disappearing_seconds: int | None = UNSET, footer: str | None = UNSET, forwarded: bool = UNSET, id: str | None = UNSET, important: bool = UNSET, mention_all: bool = UNSET, mentions: List[Address] = UNSET, metadata: Any = UNSET, reply_to: str | None = UNSET, send_at: int | None = UNSET, title: str | None = UNSET, typing_seconds: int | None = UNSET, wait_seconds: int = UNSET, idempotency_key: str | None = None) -> Message:
        """Send a list that opens with a button.

        device: The id of a device, or `default` for the only one there is.
        button: The text on the button that opens the list.
        sections: 1 to 10 parts of the list, with 10 rows in all.
        text: The words above the buttons, the cards or the list.
        to: Phone number with country code, a username such as `@demo`, or the address of a group or channel.
        any_hour: Send it at once, also outside the sending hours of this device. For a login code, for example.
        by_person: A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
        disappearing_seconds: The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
        footer: A small grey line at the end.
        forwarded: Show the message as forwarded.
        id: Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
        important: This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
        mention_all: Mention everyone in the group without listing them.
        mentions: People to mention. Write `@` and their number in the text where the name should appear.
        metadata: Your own data about this message. It comes back with the message and in its webhooks.
        reply_to: The id of the message this one answers.
        send_at: Unix time in seconds to send the message at. It is sent at once when left out.
        title: A bold line above the text.
        typing_seconds: Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
        wait_seconds: Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/messages/list", locals())

    def send_live_location(self, *, device: str, latitude: float, longitude: float, to: Destination, accuracy_meters: int | None = UNSET, any_hour: bool = UNSET, by_person: bool = UNSET, caption: str | None = UNSET, disappearing_seconds: int | None = UNSET, forwarded: bool = UNSET, heading: int | None = UNSET, id: str | None = UNSET, important: bool = UNSET, mention_all: bool = UNSET, mentions: List[Address] = UNSET, metadata: Any = UNSET, picture: Media | None = UNSET, reply_to: str | None = UNSET, send_at: int | None = UNSET, sequence: int = UNSET, speed: float | None = UNSET, typing_seconds: int | None = UNSET, wait_seconds: int = UNSET, idempotency_key: str | None = None) -> Message:
        """Send a live location.

        device: The id of a device, or `default` for the only one there is.
        latitude: Degrees north, below zero for south.
        longitude: Degrees east, below zero for west.
        to: Phone number with country code, a username such as `@demo`, or the address of a group or channel.
        accuracy_meters: How exact the place is.
        any_hour: Send it at once, also outside the sending hours of this device. For a login code, for example.
        by_person: A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
        caption: The words under the map.
        disappearing_seconds: The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
        forwarded: Show the message as forwarded.
        heading: Direction in degrees from north.
        id: Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
        important: This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
        mention_all: Mention everyone in the group without listing them.
        mentions: People to mention. Write `@` and their number in the text where the name should appear.
        metadata: Your own data about this message. It comes back with the message and in its webhooks.
        picture: Shown on the message in place of the map.
        reply_to: The id of the message this one answers.
        send_at: Unix time in seconds to send the message at. It is sent at once when left out.
        sequence: Counts up with every update of the same live location.
        speed: Meters per second.
        typing_seconds: Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
        wait_seconds: Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/messages/live-location", locals())

    def send_location(self, *, device: str, latitude: float, longitude: float, to: Destination, address: str | None = UNSET, any_hour: bool = UNSET, by_person: bool = UNSET, disappearing_seconds: int | None = UNSET, forwarded: bool = UNSET, id: str | None = UNSET, important: bool = UNSET, mention_all: bool = UNSET, mentions: List[Address] = UNSET, metadata: Any = UNSET, name: str | None = UNSET, picture: Media | None = UNSET, reply_to: str | None = UNSET, send_at: int | None = UNSET, typing_seconds: int | None = UNSET, url: str | None = UNSET, wait_seconds: int = UNSET, idempotency_key: str | None = None) -> Message:
        """Send a place on the map.

        device: The id of a device, or `default` for the only one there is.
        latitude: Degrees north, below zero for south.
        longitude: Degrees east, below zero for west.
        to: Phone number with country code, a username such as `@demo`, or the address of a group or channel.
        address: The street and town, shown under the name of the place.
        any_hour: Send it at once, also outside the sending hours of this device. For a login code, for example.
        by_person: A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
        disappearing_seconds: The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
        forwarded: Show the message as forwarded.
        id: Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
        important: This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
        mention_all: Mention everyone in the group without listing them.
        mentions: People to mention. Write `@` and their number in the text where the name should appear.
        metadata: Your own data about this message. It comes back with the message and in its webhooks.
        name: The name of the place, shown above its address.
        picture: Shown on the message in place of the map.
        reply_to: The id of the message this one answers.
        send_at: Unix time in seconds to send the message at. It is sent at once when left out.
        typing_seconds: Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
        url: A page about the place.
        wait_seconds: Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/messages/location", locals())

    def send_order(self, *, device: str, order: str, to: Destination, token: str, any_hour: bool = UNSET, by_person: bool = UNSET, currency: str | None = UNSET, disappearing_seconds: int | None = UNSET, forwarded: bool = UNSET, id: str | None = UNSET, important: bool = UNSET, items: int | None = UNSET, mention_all: bool = UNSET, mentions: List[Address] = UNSET, metadata: Any = UNSET, reply_to: str | None = UNSET, seller: str | None = UNSET, send_at: int | None = UNSET, text: str | None = UNSET, title: str | None = UNSET, total_1000: int | None = UNSET, typing_seconds: int | None = UNSET, wait_seconds: int = UNSET, idempotency_key: str | None = None) -> Message:
        """Send an order that was put together in a catalog. `business.order` reads its products with `order` and `token`.

        device: The id of a device, or `default` for the only one there is.
        order: The id of the order.
        to: Phone number with country code, a username such as `@demo`, or the address of a group or channel.
        token: Opens the order. WhatsApp makes it together with the id.
        any_hour: Send it at once, also outside the sending hours of this device. For a login code, for example.
        by_person: A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
        currency: Three letters, such as `USD` or `EUR`.
        disappearing_seconds: The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
        forwarded: Show the message as forwarded.
        id: Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
        important: This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
        items: How many products.
        mention_all: Mention everyone in the group without listing them.
        mentions: People to mention. Write `@` and their number in the text where the name should appear.
        metadata: Your own data about this message. It comes back with the message and in its webhooks.
        reply_to: The id of the message this one answers.
        seller: The business that sells them.
        send_at: Unix time in seconds to send the message at. It is sent at once when left out.
        text: The words above the buttons, the cards or the list.
        title: A bold line above the text.
        total_1000: The total times 1000.
        typing_seconds: Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
        wait_seconds: Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/messages/order", locals())

    def send_order_status(self, *, device: str, reference: str, status: OrderStep, text: str, to: Destination, any_hour: bool = UNSET, by_person: bool = UNSET, disappearing_seconds: int | None = UNSET, footer: str | None = UNSET, forwarded: bool = UNSET, id: str | None = UNSET, important: bool = UNSET, mention_all: bool = UNSET, mentions: List[Address] = UNSET, metadata: Any = UNSET, note: str | None = UNSET, reply_to: str | None = UNSET, send_at: int | None = UNSET, typing_seconds: int | None = UNSET, wait_seconds: int = UNSET, idempotency_key: str | None = None) -> Message:
        """Tell how far an order is that you sent a bill for.

        device: The id of a device, or `default` for the only one there is.
        reference: The `reference` of the bill.
        text: The words above the buttons, the cards or the list.
        to: Phone number with country code, a username such as `@demo`, or the address of a group or channel.
        any_hour: Send it at once, also outside the sending hours of this device. For a login code, for example.
        by_person: A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
        disappearing_seconds: The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
        footer: A small grey line at the end.
        forwarded: Show the message as forwarded.
        id: Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
        important: This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
        mention_all: Mention everyone in the group without listing them.
        mentions: People to mention. Write `@` and their number in the text where the name should appear.
        metadata: Your own data about this message. It comes back with the message and in its webhooks.
        note: Why, such as the reason it was cancelled.
        reply_to: The id of the message this one answers.
        send_at: Unix time in seconds to send the message at. It is sent at once when left out.
        typing_seconds: Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
        wait_seconds: Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/messages/order-status", locals())

    def send_poll(self, *, device: str, options: List[str], question: str, to: Destination, any_hour: bool = UNSET, by_person: bool = UNSET, choices: int = UNSET, disappearing_seconds: int | None = UNSET, ends_at: int | None = UNSET, forwarded: bool = UNSET, hidden_voters: bool = UNSET, id: str | None = UNSET, important: bool = UNSET, mention_all: bool = UNSET, mentions: List[Address] = UNSET, metadata: Any = UNSET, reply_to: str | None = UNSET, send_at: int | None = UNSET, typing_seconds: int | None = UNSET, wait_seconds: int = UNSET, idempotency_key: str | None = None) -> Message:
        """Send a poll.

        device: The id of a device, or `default` for the only one there is.
        options: 2 to 12 answers.
        question: What you ask.
        to: Phone number with country code, a username such as `@demo`, or the address of a group or channel.
        any_hour: Send it at once, also outside the sending hours of this device. For a login code, for example.
        by_person: A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
        choices: How many answers one person may pick. One when left out.
        disappearing_seconds: The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
        ends_at: When the voting ends, in seconds since 1970. A vote after it does not count.
        forwarded: Show the message as forwarded.
        hidden_voters: The people in the chat do not see who voted for what. You still do.
        id: Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
        important: This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
        mention_all: Mention everyone in the group without listing them.
        mentions: People to mention. Write `@` and their number in the text where the name should appear.
        metadata: Your own data about this message. It comes back with the message and in its webhooks.
        reply_to: The id of the message this one answers.
        send_at: Unix time in seconds to send the message at. It is sent at once when left out.
        typing_seconds: Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
        wait_seconds: Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/messages/poll", locals())

    def send_product(self, *, device: str, owner: Address, product_id: str, title: str, to: Destination, any_hour: bool = UNSET, by_person: bool = UNSET, currency: str | None = UNSET, description: str | None = UNSET, disappearing_seconds: int | None = UNSET, file: Media | None = UNSET, footer: str | None = UNSET, forwarded: bool = UNSET, id: str | None = UNSET, important: bool = UNSET, mention_all: bool = UNSET, mentions: List[Address] = UNSET, metadata: Any = UNSET, price: float | None = UNSET, reply_to: str | None = UNSET, sale_price: float | None = UNSET, send_at: int | None = UNSET, text: str | None = UNSET, typing_seconds: int | None = UNSET, url: str | None = UNSET, wait_seconds: int = UNSET, idempotency_key: str | None = None) -> Message:
        """Send a product of a WhatsApp catalog.

        device: The id of a device, or `default` for the only one there is.
        owner: The business that owns the catalog.
        product_id: The id of the product in your catalog.
        title: The name of the product.
        to: Phone number with country code, a username such as `@demo`, or the address of a group or channel.
        any_hour: Send it at once, also outside the sending hours of this device. For a login code, for example.
        by_person: A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
        currency: Three letters, such as `USD`.
        description: The words under the name of the product.
        disappearing_seconds: The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
        footer: A small grey line at the end.
        forwarded: Show the message as forwarded.
        id: Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
        important: This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
        mention_all: Mention everyone in the group without listing them.
        mentions: People to mention. Write `@` and their number in the text where the name should appear.
        metadata: Your own data about this message. It comes back with the message and in its webhooks.
        price: The price in the currency, such as `125000` or `9.95`.
        reply_to: The id of the message this one answers.
        sale_price: Lower than the price, which is then shown crossed out.
        send_at: Unix time in seconds to send the message at. It is sent at once when left out.
        text: The words under the product.
        typing_seconds: Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
        url: A page about the product.
        wait_seconds: Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/messages/product", locals())

    def send_products(self, *, device: str, button: str, owner: Address, sections: List[ProductGroup], text: str, to: Destination, any_hour: bool = UNSET, by_person: bool = UNSET, disappearing_seconds: int | None = UNSET, footer: str | None = UNSET, forwarded: bool = UNSET, id: str | None = UNSET, important: bool = UNSET, mention_all: bool = UNSET, mentions: List[Address] = UNSET, metadata: Any = UNSET, reply_to: str | None = UNSET, send_at: int | None = UNSET, title: str | None = UNSET, typing_seconds: int | None = UNSET, wait_seconds: int = UNSET, idempotency_key: str | None = None) -> Message:
        """Send several products of a WhatsApp catalog in one message.

        device: The id of a device, or `default` for the only one there is.
        button: The text on the button that opens the list.
        owner: The business that owns the catalog.
        sections: At most 30 products in all. The picture of the first one is on the message.
        text: The words above the buttons, the cards or the list.
        to: Phone number with country code, a username such as `@demo`, or the address of a group or channel.
        any_hour: Send it at once, also outside the sending hours of this device. For a login code, for example.
        by_person: A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
        disappearing_seconds: The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
        footer: A small grey line at the end.
        forwarded: Show the message as forwarded.
        id: Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
        important: This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
        mention_all: Mention everyone in the group without listing them.
        mentions: People to mention. Write `@` and their number in the text where the name should appear.
        metadata: Your own data about this message. It comes back with the message and in its webhooks.
        reply_to: The id of the message this one answers.
        send_at: Unix time in seconds to send the message at. It is sent at once when left out.
        title: A bold line above the text.
        typing_seconds: Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
        wait_seconds: Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/messages/products", locals())

    def send_quiz(self, *, device: str, correct: str, options: List[str], question: str, to: Destination, any_hour: bool = UNSET, by_person: bool = UNSET, disappearing_seconds: int | None = UNSET, forwarded: bool = UNSET, id: str | None = UNSET, important: bool = UNSET, mention_all: bool = UNSET, mentions: List[Address] = UNSET, metadata: Any = UNSET, reply_to: str | None = UNSET, send_at: int | None = UNSET, typing_seconds: int | None = UNSET, wait_seconds: int = UNSET, idempotency_key: str | None = None) -> Message:
        """Send a quiz: a poll with one right answer.

        device: The id of a device, or `default` for the only one there is.
        correct: The right answer, written exactly like in `options`.
        options: The answers people choose from, 2 to 12.
        question: What you ask.
        to: Phone number with country code, a username such as `@demo`, or the address of a group or channel.
        any_hour: Send it at once, also outside the sending hours of this device. For a login code, for example.
        by_person: A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
        disappearing_seconds: The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
        forwarded: Show the message as forwarded.
        id: Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
        important: This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
        mention_all: Mention everyone in the group without listing them.
        mentions: People to mention. Write `@` and their number in the text where the name should appear.
        metadata: Your own data about this message. It comes back with the message and in its webhooks.
        reply_to: The id of the message this one answers.
        send_at: Unix time in seconds to send the message at. It is sent at once when left out.
        typing_seconds: Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
        wait_seconds: Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/messages/quiz", locals())

    def send_raw(self, *, device: str, message: Any, to: Destination, any_hour: bool = UNSET, by_person: bool = UNSET, disappearing_seconds: int | None = UNSET, forwarded: bool = UNSET, id: str | None = UNSET, important: bool = UNSET, mention_all: bool = UNSET, mentions: List[Address] = UNSET, metadata: Any = UNSET, reply_to: str | None = UNSET, send_at: int | None = UNSET, typing_seconds: int | None = UNSET, wait_seconds: int = UNSET, idempotency_key: str | None = None) -> Message:
        """Send anything WhatsApp can carry, written in the form of WhatsApp's own protocol. `messages.raw` shows the form of a message you have.

        device: The id of a device, or `default` for the only one there is.
        message: Such as `{"extendedTextMessage": {"text": "Hello"}}`. Bytes are base64. It goes out as it is, without mentions or an answer added.
        to: Phone number with country code, a username such as `@demo`, or the address of a group or channel.
        any_hour: Send it at once, also outside the sending hours of this device. For a login code, for example.
        by_person: A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
        disappearing_seconds: The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
        forwarded: Show the message as forwarded.
        id: Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
        important: This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
        mention_all: Mention everyone in the group without listing them.
        mentions: People to mention. Write `@` and their number in the text where the name should appear.
        metadata: Your own data about this message. It comes back with the message and in its webhooks.
        reply_to: The id of the message this one answers.
        send_at: Unix time in seconds to send the message at. It is sent at once when left out.
        typing_seconds: Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
        wait_seconds: Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/messages/raw", locals())

    def send_sticker(self, *, device: str, file: Media, to: Destination, any_hour: bool = UNSET, by_person: bool = UNSET, disappearing_seconds: int | None = UNSET, forwarded: bool = UNSET, id: str | None = UNSET, important: bool = UNSET, mention_all: bool = UNSET, mentions: List[Address] = UNSET, metadata: Any = UNSET, reply_to: str | None = UNSET, send_at: int | None = UNSET, typing_seconds: int | None = UNSET, wait_seconds: int = UNSET, idempotency_key: str | None = None) -> Message:
        """Send a sticker. Images, GIFs and short videos are converted.

        device: The id of a device, or `default` for the only one there is.
        to: Phone number with country code, a username such as `@demo`, or the address of a group or channel.
        any_hour: Send it at once, also outside the sending hours of this device. For a login code, for example.
        by_person: A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
        disappearing_seconds: The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
        forwarded: Show the message as forwarded.
        id: Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
        important: This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
        mention_all: Mention everyone in the group without listing them.
        mentions: People to mention. Write `@` and their number in the text where the name should appear.
        metadata: Your own data about this message. It comes back with the message and in its webhooks.
        reply_to: The id of the message this one answers.
        send_at: Unix time in seconds to send the message at. It is sent at once when left out.
        typing_seconds: Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
        wait_seconds: Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/messages/sticker", locals())

    def send_template(self, *, device: str, language: str, name: str, to: Destination, any_hour: bool = UNSET, by_person: bool = UNSET, components: List[Any] = UNSET, disappearing_seconds: int | None = UNSET, forwarded: bool = UNSET, id: str | None = UNSET, important: bool = UNSET, mention_all: bool = UNSET, mentions: List[Address] = UNSET, metadata: Any = UNSET, reply_to: str | None = UNSET, send_at: int | None = UNSET, typing_seconds: int | None = UNSET, wait_seconds: int = UNSET, idempotency_key: str | None = None) -> Message:
        """Send a template that Meta approved, the only way to write first with a number on the official API. `cloud.templates` lists them.

        device: The id of a device, or `default` for the only one there is.
        language: The language of the template as Meta writes it, such as `id` or `en_US`.
        name: The name of the template, from `cloud.templates`.
        to: Phone number with country code, a username such as `@demo`, or the address of a group or channel.
        any_hour: Send it at once, also outside the sending hours of this device. For a login code, for example.
        by_person: A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
        components: What fills the blanks, in Meta's own form: `[{"type": "body", "parameters": [{"type": "text", "text": "Ben"}]}]`.
        disappearing_seconds: The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
        forwarded: Show the message as forwarded.
        id: Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
        important: This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
        mention_all: Mention everyone in the group without listing them.
        mentions: People to mention. Write `@` and their number in the text where the name should appear.
        metadata: Your own data about this message. It comes back with the message and in its webhooks.
        reply_to: The id of the message this one answers.
        send_at: Unix time in seconds to send the message at. It is sent at once when left out.
        typing_seconds: Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
        wait_seconds: Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/messages/template", locals())

    def send_text(self, *, device: str, text: str, to: Destination, any_hour: bool = UNSET, by_person: bool = UNSET, disappearing_seconds: int | None = UNSET, forwarded: bool = UNSET, id: str | None = UNSET, important: bool = UNSET, link_preview: bool = UNSET, mention_all: bool = UNSET, mentions: List[Address] = UNSET, metadata: Any = UNSET, reply_to: str | None = UNSET, send_at: int | None = UNSET, typing_seconds: int | None = UNSET, wait_seconds: int = UNSET, idempotency_key: str | None = None) -> Message:
        """Send a text message to a person, group or channel.

        device: The id of a device, or `default` for the only one there is.
        text: The words. `*bold*`, `_italic_`, `~struck~` and `` `code` `` work as in the app.
        to: Phone number with country code, a username such as `@demo`, or the address of a group or channel.
        any_hour: Send it at once, also outside the sending hours of this device. For a login code, for example.
        by_person: A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
        disappearing_seconds: The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
        forwarded: Show the message as forwarded.
        id: Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
        important: This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
        link_preview: Show a preview of the first link in the text.
        mention_all: Mention everyone in the group without listing them.
        mentions: People to mention. Write `@` and their number in the text where the name should appear.
        metadata: Your own data about this message. It comes back with the message and in its webhooks.
        reply_to: The id of the message this one answers.
        send_at: Unix time in seconds to send the message at. It is sent at once when left out.
        typing_seconds: Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
        wait_seconds: Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/messages/text", locals())

    def send_video(self, *, device: str, file: Media, to: Destination, any_hour: bool = UNSET, by_person: bool = UNSET, caption: str | None = UNSET, compress: bool = UNSET, disappearing_seconds: int | None = UNSET, forwarded: bool = UNSET, id: str | None = UNSET, important: bool = UNSET, mention_all: bool = UNSET, mentions: List[Address] = UNSET, metadata: Any = UNSET, reply_to: str | None = UNSET, send_at: int | None = UNSET, typing_seconds: int | None = UNSET, view_once: bool = UNSET, wait_seconds: int = UNSET, idempotency_key: str | None = None) -> Message:
        """Send a video.

        device: The id of a device, or `default` for the only one there is.
        to: Phone number with country code, a username such as `@demo`, or the address of a group or channel.
        any_hour: Send it at once, also outside the sending hours of this device. For a login code, for example.
        by_person: A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
        caption: The words under the file. The marks for bold and italic work here too.
        compress: Shrink it to 1280 pixels first, like the phone app does.
        disappearing_seconds: The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
        forwarded: Show the message as forwarded.
        id: Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
        important: This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
        mention_all: Mention everyone in the group without listing them.
        mentions: People to mention. Write `@` and their number in the text where the name should appear.
        metadata: Your own data about this message. It comes back with the message and in its webhooks.
        reply_to: The id of the message this one answers.
        send_at: Unix time in seconds to send the message at. It is sent at once when left out.
        typing_seconds: Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
        view_once: It opens once and is gone.
        wait_seconds: Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/messages/video", locals())

    def send_video_note(self, *, device: str, file: Media, to: Destination, any_hour: bool = UNSET, by_person: bool = UNSET, disappearing_seconds: int | None = UNSET, forwarded: bool = UNSET, id: str | None = UNSET, important: bool = UNSET, mention_all: bool = UNSET, mentions: List[Address] = UNSET, metadata: Any = UNSET, reply_to: str | None = UNSET, send_at: int | None = UNSET, typing_seconds: int | None = UNSET, wait_seconds: int = UNSET, idempotency_key: str | None = None) -> Message:
        """Send a round video note.

        device: The id of a device, or `default` for the only one there is.
        to: Phone number with country code, a username such as `@demo`, or the address of a group or channel.
        any_hour: Send it at once, also outside the sending hours of this device. For a login code, for example.
        by_person: A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
        disappearing_seconds: The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
        forwarded: Show the message as forwarded.
        id: Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
        important: This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
        mention_all: Mention everyone in the group without listing them.
        mentions: People to mention. Write `@` and their number in the text where the name should appear.
        metadata: Your own data about this message. It comes back with the message and in its webhooks.
        reply_to: The id of the message this one answers.
        send_at: Unix time in seconds to send the message at. It is sent at once when left out.
        typing_seconds: Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
        wait_seconds: Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/messages/video-note", locals())

    def send_voice(self, *, device: str, file: Media, to: Destination, any_hour: bool = UNSET, by_person: bool = UNSET, disappearing_seconds: int | None = UNSET, forwarded: bool = UNSET, id: str | None = UNSET, important: bool = UNSET, mention_all: bool = UNSET, mentions: List[Address] = UNSET, metadata: Any = UNSET, reply_to: str | None = UNSET, send_at: int | None = UNSET, typing_seconds: int | None = UNSET, view_once: bool = UNSET, wait_seconds: int = UNSET, idempotency_key: str | None = None) -> Message:
        """Send a voice note. Any audio file is converted.

        device: The id of a device, or `default` for the only one there is.
        to: Phone number with country code, a username such as `@demo`, or the address of a group or channel.
        any_hour: Send it at once, also outside the sending hours of this device. For a login code, for example.
        by_person: A person of your team wrote this, and not a program. A bot in this chat is quiet then, as it is when somebody writes on the phone.
        disappearing_seconds: The message disappears after this many seconds: 86400, 604800 or 7776000. Without this it follows the timer of the chat, and 0 lets it stay.
        forwarded: Show the message as forwarded.
        id: Your own id for this message, made with `messages.new_id`. One is made up when you leave it out.
        important: This has to arrive, such as a login code. While WhatsApp restricts this number or its phone is logged out, it goes through the device named in the setting `important_via`.
        mention_all: Mention everyone in the group without listing them.
        mentions: People to mention. Write `@` and their number in the text where the name should appear.
        metadata: Your own data about this message. It comes back with the message and in its webhooks.
        reply_to: The id of the message this one answers.
        send_at: Unix time in seconds to send the message at. It is sent at once when left out.
        typing_seconds: Show "typing" for this many seconds first, or "recording" before a voice note. At most 60.
        view_once: It opens once and is gone.
        wait_seconds: Wait up to this many seconds for WhatsApp's answer. Without it the reply comes as soon as the message is safe on disk.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/messages/voice", locals())

    def star(self, *, device: str, id: str, idempotency_key: str | None = None) -> Done:
        """Star a message.

        device: The id of a device, or `default` for the only one there is.
        id: The id of the message, from the answer to sending it or from an event.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/messages/{id}/star", locals())

    def story(self, *, device: str, id: str) -> Story:
        """Read every step of a message with its time, what your webhooks were told, and what you can do now.

        device: The id of a device, or `default` for the only one there is.
        id: The id of the message, from the answer to sending it or from an event.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/messages/{id}/story", locals())

    def unpin(self, *, device: str, id: str, idempotency_key: str | None = None) -> Sent:
        """Unpin a message.

        device: The id of a device, or `default` for the only one there is.
        id: The id of the message, from the answer to sending it or from an event.
        """
        return self._gateway.call("DELETE", "/v1/devices/{device}/messages/{id}/pin", locals())

    def unreact(self, *, device: str, id: str, idempotency_key: str | None = None) -> Sent:
        """Take a reaction back.

        device: The id of a device, or `default` for the only one there is.
        id: The id of the message, from the answer to sending it or from an event.
        """
        return self._gateway.call("DELETE", "/v1/devices/{device}/messages/{id}/reaction", locals())

    def unstar(self, *, device: str, id: str, idempotency_key: str | None = None) -> Done:
        """Remove the star from a message.

        device: The id of a device, or `default` for the only one there is.
        id: The id of the message, from the answer to sending it or from an event.
        """
        return self._gateway.call("DELETE", "/v1/devices/{device}/messages/{id}/star", locals())

    def vote(self, *, device: str, id: str, options: List[str], idempotency_key: str | None = None) -> Sent:
        """Vote in a poll or a quiz. The options replace an earlier vote.

        device: The id of a device, or `default` for the only one there is.
        id: The id of the message, from the answer to sending it or from an event.
        options: The answers, written exactly like in the poll. None takes the vote back.
        """
        return self._gateway.call("PUT", "/v1/devices/{device}/messages/{id}/vote", locals())

    def votes(self, *, device: str, id: str) -> List[Tally]:
        """Count the votes of a poll or quiz, or the answers to an event.

        device: The id of a device, or `default` for the only one there is.
        id: The id of the message, from the answer to sending it or from an event.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/messages/{id}/votes", locals())

    def waiting(self) -> List[Waiting]:
        """List the messages that wait until a person approves them, the oldest first."""
        return self._gateway.call("GET", "/v1/approvals", locals())

    def words(self, *, device: str, id: str, language: str | None = UNSET, idempotency_key: str | None = None) -> Words:
        """Write down what somebody says in a voice message or a video. The words stay with the message, as `transcript` in its metadata.

        device: The id of a device, or `default` for the only one there is.
        id: The id of the message, from the answer to sending it or from an event.
        language: The language that is spoken, such as `id`. Found by itself when left out.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/messages/{id}/words", locals())


class OptOutsApi(Methods):
    def add(self, *, device: str, contact: str, idempotency_key: str | None = None) -> Done:
        """Leave a person out of every blast.

        device: The id of a device, or `default` for the only one there is.
        contact: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        """
        return self._gateway.call("PUT", "/v1/devices/{device}/opt-outs/{contact}", locals())

    def list(self, *, device: str) -> List[OptOut]:
        """List the people who get no blasts.

        device: The id of a device, or `default` for the only one there is.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/opt-outs", locals())

    def remove(self, *, device: str, contact: str, idempotency_key: str | None = None) -> Done:
        """Let a person get blasts again. Only do this when they agreed.

        device: The id of a device, or `default` for the only one there is.
        contact: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        """
        return self._gateway.call("DELETE", "/v1/devices/{device}/opt-outs/{contact}", locals())


class PluginsApi(Methods):
    def catalog(self) -> List[PluginHead]:
        """List the plugins that come with WavePost, with the settings each one has."""
        return self._gateway.call("GET", "/v1/plugins/catalog", locals())

    def delete(self, *, id: str, idempotency_key: str | None = None) -> Done:
        """Remove a plugin with everything it kept.

        id: The id of the plugin, from `plugins.list`.
        """
        return self._gateway.call("DELETE", "/v1/plugins/{id}", locals())

    def get(self, *, id: str) -> WithSource:
        """Read one plugin with its source.

        id: The id of the plugin, from `plugins.list`.
        """
        return self._gateway.call("GET", "/v1/plugins/{id}", locals())

    def install(self, *, device: str | None = UNSET, from_: str | None = UNSET, permissions: List[Scope] | None = UNSET, settings: Dict[str, Any] = UNSET, source: str | None = UNSET, idempotency_key: str | None = None) -> Plugin:
        """Install a plugin from the catalog or from its source. An id that is there already gets the new source and keeps its settings.

        device: The only device it hears and uses. `*`, or nothing, for all of them.
        from_: The id of a plugin from `plugins.catalog`.
        permissions: What it may do. `read` and `send` when you leave this out.
        settings: Values for its fields, by name.
        source: Or the plugin itself: one JavaScript file.
        """
        return self._gateway.call("POST", "/v1/plugins", locals())

    def list(self) -> List[Plugin]:
        """List the plugins, and how each one does."""
        return self._gateway.call("GET", "/v1/plugins", locals())

    def log(self, *, id: str) -> PluginLog:
        """Read the last lines a plugin wrote, and how many events it missed.

        id: The id of the plugin, from `plugins.list`.
        """
        return self._gateway.call("GET", "/v1/plugins/{id}/log", locals())

    def update(self, *, id: str, device: str | None = UNSET, paused: bool | None = UNSET, permissions: List[Literal["read"] | Literal["send"] | Literal["manage"] | Literal["privacy"] | Literal["delete"] | Literal["session"] | Literal["admin"] | Literal["files"]] | None = UNSET, settings: Dict[str, Any] = UNSET, idempotency_key: str | None = None) -> Plugin:
        """Change the settings, the permissions or the device of a plugin, pause it, or let it go on.

        id: The id of the plugin, from `plugins.list`.
        device: The only device it hears and uses. `*` for all of them.
        paused: The webhook stays and gets nothing.
        permissions: What it may do from now on. Left out, this stays as it is.
        settings: Only the settings you send change. `null` takes one away.
        """
        return self._gateway.call("PATCH", "/v1/plugins/{id}", locals())


class PrivacyApi(Methods):
    def change(self, *, device: str, setting: Literal["last_seen", "online", "picture", "about", "group_add", "read_receipts", "calls", "messages", "stickers"] | Literal["defense"], value: Literal["everyone", "contacts", "nobody"] | Literal["contacts_except"] | Literal["chosen_contacts"] | Literal["chosen_list"] | Literal["same_as_last_seen"] | Literal["known"] | Literal["off"] | Literal["on"], idempotency_key: str | None = None) -> Done:
        """Change who can see or do one thing.

        device: The id of a device, or `default` for the only one there is.
        setting: What it is about, such as the last time online or the picture.
        value: Who may see it.
        """
        return self._gateway.call("PUT", "/v1/devices/{device}/privacy/{setting}", locals())

    def get(self, *, device: str) -> Privacy:
        """Read who can see what of this number.

        device: The id of a device, or `default` for the only one there is.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/privacy", locals())

    def link_previews(self, *, device: str, on: bool, idempotency_key: str | None = None) -> Done:
        """Choose whether the phone and all linked devices of this number make previews of links.

        device: The id of a device, or `default` for the only one there is.
        on: `true` makes previews, `false` stops them.
        """
        return self._gateway.call("PUT", "/v1/devices/{device}/privacy/link-previews", locals())

    def new_chats_disappear(self, *, device: str, seconds: int, idempotency_key: str | None = None) -> Done:
        """Set the timer that new chats begin with. 0 lets messages stay.

        device: The id of a device, or `default` for the only one there is.
        seconds: 0, 86400, 604800 or 7776000.
        """
        return self._gateway.call("PUT", "/v1/devices/{device}/privacy/new-chats-disappear", locals())


class ProfileApi(Methods):
    def devices(self, *, device: str) -> List[LinkedDevice]:
        """List the phone and the programs that are linked to this number. WhatsApp tells their numbers, not their names.

        device: The id of a device, or `default` for the only one there is.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/profile/devices", locals())

    def presence(self, *, device: str, presence: Presence, idempotency_key: str | None = None) -> Done:
        """Show this number as online or offline. While it is online, its phone stays silent for new messages.

        device: The id of a device, or `default` for the only one there is.
        presence: Whether people see this number as online.
        """
        return self._gateway.call("PUT", "/v1/devices/{device}/profile/presence", locals())

    def remove_note(self, *, device: str, idempotency_key: str | None = None) -> Done:
        """Remove the short text status.

        device: The id of a device, or `default` for the only one there is.
        """
        return self._gateway.call("DELETE", "/v1/devices/{device}/profile/note", locals())

    def remove_picture(self, *, device: str, idempotency_key: str | None = None) -> Done:
        """Remove the profile picture.

        device: The id of a device, or `default` for the only one there is.
        """
        return self._gateway.call("DELETE", "/v1/devices/{device}/profile/picture", locals())

    def set_about(self, *, device: str, about: str = UNSET, idempotency_key: str | None = None) -> Done:
        """Change the about text.

        device: The id of a device, or `default` for the only one there is.
        about: The line under the name. Empty takes it away.
        """
        return self._gateway.call("PUT", "/v1/devices/{device}/profile/about", locals())

    def set_name(self, *, device: str, name: str, idempotency_key: str | None = None) -> Done:
        """Change the name other people see.

        device: The id of a device, or `default` for the only one there is.
        name: The name people see who have not saved this number.
        """
        return self._gateway.call("PUT", "/v1/devices/{device}/profile/name", locals())

    def set_note(self, *, device: str, text: str, emoji: str | None = UNSET, ends_after_seconds: int | None = UNSET, idempotency_key: str | None = None) -> Done:
        """Set a short text status with an emoji that can end by itself.

        device: The id of a device, or `default` for the only one there is.
        text: The note people see at the picture of this number.
        emoji: One emoji beside the note.
        ends_after_seconds: How long the note stays. Without it, until you remove it.
        """
        return self._gateway.call("PUT", "/v1/devices/{device}/profile/note", locals())

    def set_picture(self, *, device: str, picture: Media, idempotency_key: str | None = None) -> Done:
        """Change the profile picture.

        device: The id of a device, or `default` for the only one there is.
        """
        return self._gateway.call("PUT", "/v1/devices/{device}/profile/picture", locals())


class ProxiesApi(Methods):
    def add(self, *, address: str, most: int | None = UNSET, idempotency_key: str | None = None) -> Listed:
        """Add a proxy to the shared list. Some numbers move to it, and all others keep theirs.

        address: Such as `socks5://user:password@host:1080`.
        most: So many numbers go through it at most, for a provider that allows only some.
        """
        return self._gateway.call("POST", "/v1/proxies", locals())

    def change(self, *, proxy: str, address: str, most: int | None = UNSET, idempotency_key: str | None = None) -> Listed:
        """Give a proxy of the shared list another address.

        proxy: The id of the proxy, from `proxies.list`.
        address: The new address. The numbers of the old one move here.
        most: So many numbers go through it at most. Left out, there is no limit.
        """
        return self._gateway.call("PUT", "/v1/proxies/{proxy}", locals())

    def list(self) -> List[Listed]:
        """List the proxies your numbers share, and which number goes through which."""
        return self._gateway.call("GET", "/v1/proxies", locals())

    def remove(self, *, proxy: str, idempotency_key: str | None = None) -> Done:
        """Take a proxy off the shared list. Its numbers move to the others.

        proxy: The id of the proxy, from `proxies.list`.
        """
        return self._gateway.call("DELETE", "/v1/proxies/{proxy}", locals())

    def test(self, *, proxy: str, idempotency_key: str | None = None) -> ProxyTried:
        """Try a proxy: whether WhatsApp can be reached through it, from which address it leaves, and in which country.

        proxy: The id of the proxy, from `proxies.list`.
        """
        return self._gateway.call("POST", "/v1/proxies/{proxy}/test", locals())


class QuickRepliesApi(Methods):
    def delete(self, *, device: str, id: str, idempotency_key: str | None = None) -> Done:
        """Delete a quick reply.

        device: The id of a device, or `default` for the only one there is.
        id: The id of the quick reply, from `quick_replies.list`.
        """
        return self._gateway.call("DELETE", "/v1/devices/{device}/quick-replies/{id}", locals())

    def save(self, *, device: str, id: str, message: str, shortcut: str, keywords: List[str] = UNSET, idempotency_key: str | None = None) -> Done:
        """Save a quick reply that also appears in WhatsApp Business.

        device: The id of a device, or `default` for the only one there is.
        id: The id of the quick reply, from `quick_replies.list`.
        message: The words it writes.
        shortcut: What you type after `/`.
        keywords: Other words that find it in the app.
        """
        return self._gateway.call("PUT", "/v1/devices/{device}/quick-replies/{id}", locals())


class RelayApi(Methods):
    def connect(self, *, device: str, number: Address, url: str, gateway: str | None = UNSET, name: str | None = UNSET, secret: str | None = UNSET, idempotency_key: str | None = None) -> Relay:
        """Hand the messages of a device to a program of yours in place of a linked phone, for a web chat, SMS or any other way to people.

        device: The id of a device, or `default` for the only one there is.
        number: The phone number that this device stands for, with country code.
        url: Where your program takes messages. Each one arrives as a POST with a JSON body.
        gateway: Where your program reaches this gateway, such as `https://wavepost.example.com`. It stands in front of the links to files.
        name: The name of the device as others see it.
        secret: Signs every request in the header `X-Hub-Signature-256`, as webhooks are signed. WavePost makes one when you give none.
        """
        return self._gateway.call("PUT", "/v1/devices/{device}/relay", locals())

    def disconnect(self, *, device: str, idempotency_key: str | None = None) -> Done:
        """Stop handing the messages of a device to a program. Its chats stay, and it can be linked to a phone afterwards.

        device: The id of a device, or `default` for the only one there is.
        """
        return self._gateway.call("DELETE", "/v1/devices/{device}/relay", locals())

    def get(self, *, device: str) -> Relay:
        """Read which program carries the messages of a device.

        device: The id of a device, or `default` for the only one there is.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/relay", locals())

    def receive(self, *, device: str, content: Content, from_: Address, at: int | None = UNSET, group: Address | None = UNSET, id: str | None = UNSET, name: str | None = UNSET, reply_to: str | None = UNSET, idempotency_key: str | None = None) -> RelayTaken:
        """Your program hands in a message that somebody wrote. Webhooks, bots and Chatwoot get it like one from WhatsApp.

        device: The id of a device, or `default` for the only one there is.
        content: What it says, in the form that messages have everywhere here, such as `{"type": "text", "text": "Hi"}`.
        from_: Who wrote it: a phone number with country code.
        at: When it was written, in unix seconds. Now when left out.
        group: The address of the group it was written in. Left out for a message to this device alone.
        id: Your own id of the message, up to 128 characters. The same id is taken once, so you can safely send it again.
        name: The name of the person who wrote it.
        reply_to: The id of the message it answers.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/relay/messages", locals())

    def status(self, *, device: str, ids: List[str], state: RelayState, at: int | None = UNSET, from_: Address | None = UNSET, reason: str | None = UNSET, idempotency_key: str | None = None) -> Done:
        """Your program tells that messages were delivered, read or played, or that they failed.

        device: The id of a device, or `default` for the only one there is.
        ids: The ids that WavePost gave with the messages, up to 100.
        state: What became of them.
        at: When it happened, in unix seconds. Now when left out.
        from_: Who got or read it. Needed for a message in a group.
        reason: Why a message failed, in a sentence.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/relay/status", locals())


class RulesApi(Methods):
    def create(self, *, device: str, chats: Where = UNSET, cooldown_seconds: int | None = UNSET, first_only: bool = UNSET, follow_up: str | None = UNSET, forward_to: Address | None = UNSET, from_: List[Address] = UNSET, go_on: bool = UNSET, hours: Hours | None = UNSET, kinds: List[str] = UNSET, label: str | None = UNSET, mark_read: bool = UNSET, match: Match = UNSET, most_answers_per_hour: int | None = UNSET, name: str = UNSET, paused: bool = UNSET, quote: bool = UNSET, react: str | None = UNSET, reply: Content | None = UNSET, typing_seconds: int = UNSET, words: List[str] = UNSET, idempotency_key: str | None = None) -> Rule:
        """Answer, react, label or forward by itself when a message fits.

        device: The id of a device, or `default` for the only one there is.
        chats: Where the rule counts: `direct` for chats with one person, `groups` or `everywhere`.
        cooldown_seconds: The same person sets this rule off once in this time. 60 when left out, so two robots cannot chat for ever.
        first_only: Only the first message a person ever sends, for a welcome.
        follow_up: Start this follow-up for the person. Nothing changes for somebody who is in the middle of it.
        from_: Only messages from these people.
        go_on: Try the rules after this one too.
        kinds: Only messages of these kinds, such as `voice` or `image`. Every kind when left out.
        label: Put this label on the chat.
        mark_read: The message is marked as read.
        match: `contains` one of the words, is `exact` one of them, `starts_with` one, or fits a `pattern`, a regular expression.
        most_answers_per_hour: So many automatic answers one chat gets in an hour, and three times as many in a day. After that the rule is quiet there, because another robot is probably answering it. 20 when left out, 0 means no limit.
        name: What you call the rule in lists.
        paused: The rule stays and does nothing.
        quote: Quote the message in the reply.
        react: An emoji the message gets.
        reply: `{{name}}`, `{{phone}}` and `{{text}}` are filled in.
        typing_seconds: Show "typing" for this long before the reply. At most 30.
        words: Upper and lower case count as the same. Empty means every message.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/rules", locals())

    def delete(self, *, device: str, id: str, idempotency_key: str | None = None) -> Done:
        """Remove a rule.

        device: The id of a device, or `default` for the only one there is.
        id: The id of the rule, from `rules.list`.
        """
        return self._gateway.call("DELETE", "/v1/devices/{device}/rules/{id}", locals())

    def get(self, *, device: str, id: str) -> Rule:
        """Read one rule.

        device: The id of a device, or `default` for the only one there is.
        id: The id of the rule, from `rules.list`.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/rules/{id}", locals())

    def list(self, *, device: str) -> List[Rule]:
        """List the automatic answers of a device.

        device: The id of a device, or `default` for the only one there is.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/rules", locals())

    def test(self, *, device: str, text: str, group: bool = UNSET, idempotency_key: str | None = None) -> List[Tried]:
        """See which automatic answer a text would get, and why the others stay quiet. Nothing goes to WhatsApp.

        device: The id of a device, or `default` for the only one there is.
        text: What somebody would write.
        group: As if it was written in a group.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/rules/test", locals())

    def update(self, *, device: str, id: str, chats: Literal["direct", "groups", "everywhere"] = UNSET, cooldown_seconds: int | None = UNSET, first_only: bool = UNSET, follow_up: str | None = UNSET, forward_to: str | None = UNSET, from_: List[str] = UNSET, go_on: bool = UNSET, hours: RulesUpdateHours | None = UNSET, kinds: List[str] = UNSET, label: str | None = UNSET, mark_read: bool = UNSET, match: Literal["starts_with"] | Literal["contains"] | Literal["exact"] | Literal["pattern"] = UNSET, most_answers_per_hour: int | None = UNSET, name: str = UNSET, paused: bool = UNSET, quote: bool = UNSET, react: str | None = UNSET, reply: RulesUpdateReplyText | RulesUpdateReplyLink | RulesUpdateReplyImage | RulesUpdateReplyVideo | RulesUpdateReplyGif | RulesUpdateReplyVideoNote | RulesUpdateReplyVoice | RulesUpdateReplyAudio | RulesUpdateReplyDocument | RulesUpdateReplySticker | RulesUpdateReplyLocation | RulesUpdateReplyLiveLocation | RulesUpdateReplyContacts | RulesUpdateReplyPoll | RulesUpdateReplyQuiz | RulesUpdateReplyEvent | RulesUpdateReplyList | RulesUpdateReplyButtons | RulesUpdateReplyCarousel | RulesUpdateReplyProduct | RulesUpdateReplyProducts | RulesUpdateReplyCatalog | RulesUpdateReplyOrder | RulesUpdateReplyBill | RulesUpdateReplyOrderStatus | RulesUpdateReplyInvoice | RulesUpdateReplyPaymentRequest | RulesUpdateReplyScheduledCall | RulesUpdateReplyChannelInvite | RulesUpdateReplyRaw | RulesUpdateReplyGroupInvite | RulesUpdateReplyChannelAdminInvite | RulesUpdateReplyAlbum | RulesUpdateReplyPhoneRequest | RulesUpdateReplyLocationRequest | RulesUpdateReplyTemplate | RulesUpdateReplyFlow | RulesUpdateReplyOther | RulesUpdateReplyUnreadable | RulesUpdateReplyChoice | None = UNSET, typing_seconds: int = UNSET, words: List[str] = UNSET, idempotency_key: str | None = None) -> Rule:
        """Change a rule. Only the fields you send change.

        device: The id of a device, or `default` for the only one there is.
        chats: Where the rule counts: `direct` for chats with one person, `groups` or `everywhere`.
        cooldown_seconds: The same person sets this rule off once in this time. 60 when left out, so two robots cannot chat for ever.
        first_only: Only the first message a person ever sends, for a welcome.
        follow_up: Start this follow-up for the person. Nothing changes for somebody who is in the middle of it.
        forward_to: A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
        from_: Only messages from these people.
        go_on: Try the rules after this one too.
        hours: Opening hours on the clock of a place.
        kinds: Only messages of these kinds, such as `voice` or `image`. Every kind when left out.
        label: Put this label on the chat.
        mark_read: The message is marked as read.
        match: `contains` one of the words, is `exact` one of them, `starts_with` one, or fits a `pattern`, a regular expression.
        most_answers_per_hour: So many automatic answers one chat gets in an hour, and three times as many in a day. After that the rule is quiet there, because another robot is probably answering it. 20 when left out, 0 means no limit.
        name: What you call the rule in lists.
        paused: The rule stays and does nothing.
        quote: Quote the message in the reply.
        react: An emoji the message gets.
        reply: `{{name}}`, `{{phone}}` and `{{text}}` are filled in.
        typing_seconds: Show "typing" for this long before the reply. At most 30.
        words: Upper and lower case count as the same. Empty means every message.
        """
        return self._gateway.call("PATCH", "/v1/devices/{device}/rules/{id}", locals())


class SchedulesApi(Methods):
    def cancel(self, *, device: str, id: str, idempotency_key: str | None = None) -> Schedule:
        """End a schedule for good.

        device: The id of a device, or `default` for the only one there is.
        id: The id of the schedule, from `schedules.list`.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/schedules/{id}/cancel", locals())

    def create(self, *, device: str, first_at: int, to: Destination, bot: Begin | None = UNSET, content: Content | None = UNSET, day_of_month: int | None = UNSET, ends_at: int | None = UNSET, extras: Extras = UNSET, most: int | None = UNSET, name: str | None = UNSET, repeat: Repeat = UNSET, timezone: str | None = UNSET, weekdays: List[int] = UNSET, idempotency_key: str | None = None) -> Schedule:
        """Send a message later, or let a bot begin, once or every hour, day, week or month.

        device: The id of a device, or `default` for the only one there is.
        first_at: The first time, in Unix seconds.
        bot: A bot begins a conversation at that time, in place of a message.
        content: What to send. Leave it out when a bot begins instead.
        day_of_month: For a monthly repeat, 1 to 31. A shorter month uses its last day.
        ends_at: No more after this moment, in Unix seconds.
        most: Stop after this many messages.
        name: Your own name for it.
        repeat: How often it goes out again. Without it, once.
        timezone: The clock the repeats follow, such as `Europe/London`. Summer time is taken into account. UTC when left out.
        weekdays: For a weekly repeat: 0 or 7 is Sunday, 6 is Saturday. The day of `first_at` when left out.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/schedules", locals())

    def get(self, *, device: str, id: str) -> Schedule:
        """Read one schedule.

        device: The id of a device, or `default` for the only one there is.
        id: The id of the schedule, from `schedules.list`.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/schedules/{id}", locals())

    def list(self, *, device: str, status: str | None = UNSET) -> List[Schedule]:
        """List the messages planned for later, the next one first.

        device: The id of a device, or `default` for the only one there is.
        status: Only schedules in this state.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/schedules", locals())

    def pause(self, *, device: str, id: str, idempotency_key: str | None = None) -> Schedule:
        """Pause a schedule.

        device: The id of a device, or `default` for the only one there is.
        id: The id of the schedule, from `schedules.list`.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/schedules/{id}/pause", locals())

    def resume(self, *, device: str, id: str, idempotency_key: str | None = None) -> Schedule:
        """Continue a paused schedule. What it missed is not sent afterwards.

        device: The id of a device, or `default` for the only one there is.
        id: The id of the schedule, from `schedules.list`.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/schedules/{id}/resume", locals())


class ServerApi(Methods):
    def audit(self, *, before: int | None = UNSET, device: str | None = UNSET, failed: bool = UNSET, key: str | None = UNSET, limit: int | None = UNSET, operation: str | None = UNSET, since: int | None = UNSET, until: int | None = UNSET) -> Page:
        """Read who did what in the last 90 days: each request that changed something, its key, its address and how it ended.

        before: Continue from `next_before` of the page you have.
        device: Only what was done on this device.
        failed: Only what was refused or failed.
        key: The id of an API key, or `owner`.
        limit: 1 to 1000, 100 when left out.
        operation: Such as `messages.send`, or `messages` for all of that area.
        since: Unix seconds.
        until: Unix seconds.
        """
        return self._gateway.call("GET", "/v1/server/audit", locals())

    def change_settings(self, *, settings: Dict[str, str | None], idempotency_key: str | None = None) -> List[Active]:
        """Change settings of the server. They are checked, kept in `settings.env` in its data folder, and count from its next start on. The answer shows every setting as it will be.

        settings: Such as `{"WAVEPOST_KEEP_FILES_DAYS": "90"}`. `null` takes a setting away. docs/settings.md lists all of them.
        """
        return self._gateway.call("PATCH", "/v1/server/settings", locals())

    def health(self) -> Condition:
        """Read how the server is doing, in words: the disk, memory, faults, the bucket, the live copy and its version, and what to do about each."""
        return self._gateway.call("GET", "/v1/server/health", locals())

    def info(self) -> ServerInfo:
        """Read the version and the limits of this server, and whether a newer version is out."""
        return self._gateway.call("GET", "/v1/server", locals())

    def log(self) -> List[Line]:
        """Read the last 300 warnings and errors of this server, newest first. They are kept until it ends."""
        return self._gateway.call("GET", "/v1/server/log", locals())

    def metrics(self) -> Metrics:
        """Read what the server handled since its start, and the memory and disk it uses."""
        return self._gateway.call("GET", "/v1/server/metrics", locals())

    def restart(self, *, idempotency_key: str | None = None) -> Done:
        """End the program in order and start it again at once. Numbers are back within seconds, and nothing that waits is lost."""
        return self._gateway.call("POST", "/v1/server/restart", locals())

    def settings(self) -> List[Active]:
        """Read which settings the server was started with. A secret is only named."""
        return self._gateway.call("GET", "/v1/server/settings", locals())

    def stats(self, *, chat: str | None = UNSET, days: int | None = UNSET, each: Literal["day", "hour"] = UNSET, time_zone: str | None = UNSET) -> Stats:
        """Count the messages of all your devices: by day or hour, by kind, by hour of the day, and the busiest chats.

        chat: Only this chat. For a group the answer also says who wrote most.
        days: This many days, today included: 1 to 366, 30 when left out.
        each: One number per day, or per hour for at most 31 days.
        time_zone: Such as `Europe/London`. Where a day begins depends on it. UTC when left out.
        """
        return self._gateway.call("GET", "/v1/server/stats", locals())

    def update(self, *, idempotency_key: str | None = None) -> Release:
        """Install the newest version and start it. It is fetched from our releases, its signature is checked, and it first opens a copy of your data. If it does not start, the version before goes on. Takes up to a few minutes, and numbers are away for seconds."""
        return self._gateway.call("POST", "/v1/server/update", locals())


class SpeechApi(Methods):
    def say(self, *, text: str, speed: float | None = UNSET, voice: str | None = UNSET, idempotency_key: str | None = None) -> Ready:
        """Speak a text into a file, to send as a voice message or to play in a call. It needs a speech server in the settings.

        text: At most 4096 characters.
        speed: From 0.25 to 4. 1 is normal.
        voice: One of `speech.voices`. The one of the server's settings when left out.
        """
        return self._gateway.call("POST", "/v1/speech", locals())

    def voices(self) -> List[Voice]:
        """List the voices of the speech server."""
        return self._gateway.call("GET", "/v1/speech/voices", locals())


class StatusApi(Methods):
    def delete(self, *, device: str, id: str, idempotency_key: str | None = None) -> Sent:
        """Delete a status update for everyone who can see it.

        device: The id of a device, or `default` for the only one there is.
        id: The id of the message, from the answer to sending it or from an event.
        """
        return self._gateway.call("DELETE", "/v1/devices/{device}/status/{id}", locals())

    def list(self, *, device: str, contact: str | None = UNSET) -> List[Message]:
        """List the status updates of the last 24 hours, your own and those of contacts, newest first.

        device: The id of a device, or `default` for the only one there is.
        contact: Only the updates of this person.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/status", locals())

    def post_image(self, *, device: str, file: Media, audience: List[Address] = UNSET, caption: str | None = UNSET, group: Address | None = UNSET, reshare: bool = UNSET, send_at: int | None = UNSET, wait_seconds: int = UNSET, idempotency_key: str | None = None) -> Message:
        """Post an image as a status update.

        device: The id of a device, or `default` for the only one there is.
        audience: Who can see it. Everyone in the address book when left out.
        caption: The words under the file. The marks for bold and italic work here too.
        group: Post it in the status of this group. Its members see it, and `audience` stays empty.
        reshare: Let the people who see it share it further.
        send_at: Unix time in seconds to post it at. It is posted at once when left out.
        wait_seconds: Wait up to this many seconds for WhatsApp's answer.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/status/image", locals())

    def post_text(self, *, device: str, text: str, audience: List[Address] = UNSET, background: str | None = UNSET, color: str | None = UNSET, font: Font = UNSET, group: Address | None = UNSET, link_preview: bool = UNSET, reshare: bool = UNSET, send_at: int | None = UNSET, wait_seconds: int = UNSET, idempotency_key: str | None = None) -> Message:
        """Post a text as a status update.

        device: The id of a device, or `default` for the only one there is.
        text: The words of the status.
        audience: Who can see it. Everyone in the address book when left out.
        background: The colour behind the text, such as `#1F7A5C`.
        color: The colour of the text. White when left out.
        font: The letters of the status.
        group: Post it in the status of this group. Its members see it, and `audience` stays empty.
        link_preview: Show the page behind the first link in the text, with its picture.
        reshare: Let the people who see it share it further.
        send_at: Unix time in seconds to post it at. It is posted at once when left out.
        wait_seconds: Wait up to this many seconds for WhatsApp's answer.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/status/text", locals())

    def post_video(self, *, device: str, file: Media, audience: List[Address] = UNSET, caption: str | None = UNSET, group: Address | None = UNSET, reshare: bool = UNSET, send_at: int | None = UNSET, wait_seconds: int = UNSET, idempotency_key: str | None = None) -> Message:
        """Post a video as a status update.

        device: The id of a device, or `default` for the only one there is.
        audience: Who can see it. Everyone in the address book when left out.
        caption: The words under the file. The marks for bold and italic work here too.
        group: Post it in the status of this group. Its members see it, and `audience` stays empty.
        reshare: Let the people who see it share it further.
        send_at: Unix time in seconds to post it at. It is posted at once when left out.
        wait_seconds: Wait up to this many seconds for WhatsApp's answer.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/status/video", locals())

    def post_voice(self, *, device: str, file: Media, audience: List[Address] = UNSET, group: Address | None = UNSET, reshare: bool = UNSET, send_at: int | None = UNSET, wait_seconds: int = UNSET, idempotency_key: str | None = None) -> Message:
        """Post a voice note as a status update. Any audio file is converted.

        device: The id of a device, or `default` for the only one there is.
        audience: Who can hear it. Everyone in the address book when left out.
        group: Post it in the status of this group. Its members see it, and `audience` stays empty.
        reshare: Let the people who see it share it further.
        send_at: Unix time in seconds to post it at. It is posted at once when left out.
        wait_seconds: Wait up to this many seconds for WhatsApp's answer.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/status/voice", locals())

    def send_more(self, *, device: str, id: str, audience: List[str], idempotency_key: str | None = None) -> Message:
        """Show a status that is out already to more people, for the rest of its 24 hours.

        device: The id of a device, or `default` for the only one there is.
        id: The id of the message, from the answer to sending it or from an event.
        audience: The people who should see the status too, by phone number.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/status/{id}/audience", locals())


class TemplatesApi(Methods):
    def delete(self, *, id: str, idempotency_key: str | None = None) -> Done:
        """Delete a template.

        id: The id of the template. You choose it when you save one.
        """
        return self._gateway.call("DELETE", "/v1/templates/{id}", locals())

    def get(self, *, id: str) -> Template:
        """Read one template.

        id: The id of the template. You choose it when you save one.
        """
        return self._gateway.call("GET", "/v1/templates/{id}", locals())

    def list(self) -> List[Template]:
        """List the templates."""
        return self._gateway.call("GET", "/v1/templates", locals())

    def save(self, *, id: str, content: TemplatesSaveContentText | TemplatesSaveContentLink | TemplatesSaveContentImage | TemplatesSaveContentVideo | TemplatesSaveContentGif | TemplatesSaveContentVideoNote | TemplatesSaveContentVoice | TemplatesSaveContentAudio | TemplatesSaveContentDocument | TemplatesSaveContentSticker | TemplatesSaveContentLocation | TemplatesSaveContentLiveLocation | TemplatesSaveContentContacts | TemplatesSaveContentPoll | TemplatesSaveContentQuiz | TemplatesSaveContentEvent | TemplatesSaveContentList | TemplatesSaveContentButtons | TemplatesSaveContentCarousel | TemplatesSaveContentProduct | TemplatesSaveContentProducts | TemplatesSaveContentCatalog | TemplatesSaveContentOrder | TemplatesSaveContentBill | TemplatesSaveContentOrderStatus | TemplatesSaveContentInvoice | TemplatesSaveContentPaymentRequest | TemplatesSaveContentScheduledCall | TemplatesSaveContentChannelInvite | TemplatesSaveContentRaw | TemplatesSaveContentGroupInvite | TemplatesSaveContentChannelAdminInvite | TemplatesSaveContentAlbum | TemplatesSaveContentPhoneRequest | TemplatesSaveContentLocationRequest | TemplatesSaveContentTemplate | TemplatesSaveContentFlow | TemplatesSaveContentOther | TemplatesSaveContentUnreadable | TemplatesSaveContentChoice, idempotency_key: str | None = None) -> Template:
        """Keep a message with places to fill in, such as `Hi {{name}}`.

        id: Your own name for it, such as `welcome`.
        content: Any kind of message. Its texts may hold places such as `{{name}}`.
        """
        return self._gateway.call("PUT", "/v1/templates/{id}", locals())

    def send(self, *, device: str, template: str, to: str, metadata: Any = UNSET, send_at: int | None = UNSET, variables: Dict[str, str] = UNSET, idempotency_key: str | None = None) -> Message:
        """Send a template with its places filled in.

        device: The id of a device, or `default` for the only one there is.
        template: The id of the template.
        to: Who gets a message: a phone number with country code, a username such as `@demo`, or the address of a group or channel.
        metadata: Your own data about the message.
        send_at: Unix time in seconds. Sent now when left out.
        variables: What stands in its open places, each by its name.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/templates/{template}/send", locals())


class WebhooksApi(Methods):
    def create(self, *, accept_invalid_certificate: bool = UNSET, chats: List[Address] = UNSET, collect_seconds: int = UNSET, device: str = UNSET, embed_files_mb: int = UNSET, embed_raw: bool = UNSET, event_in_address: bool = UNSET, events: List[str] = UNSET, form: Form = UNSET, headers: Dict[str, str] = UNSET, kinds: List[str] = UNSET, once: bool = UNSET, pause_after_failures: int = UNSET, paused: bool = UNSET, retries: int | None = UNSET, retry_same_wait: bool = UNSET, retry_wait_seconds: int | None = UNSET, secret: str | None = UNSET, skip_channels: bool = UNSET, skip_direct: bool = UNSET, skip_groups: bool = UNSET, skip_own: bool = UNSET, skip_statuses: bool = UNSET, until: int | None = UNSET, url: str = UNSET, idempotency_key: str | None = None) -> Webhook:
        """Send events to an address of yours, of one device or of all.

        accept_invalid_certificate: Accept a certificate that cannot be verified. Only for a receiver on your own network.
        chats: Only events of these chats. Empty means every chat.
        collect_seconds: Wait this many seconds after a message for more of the same chat, and give them in one event. Its `payload` is the first message, and `payload.messages` holds all of them. After a minute the event goes out in any case.
        device: The device to listen to. Every device when left out.
        embed_files_mb: Put the file of a message into its event as base64 when it is at most this many megabytes. Zero puts in none.
        embed_raw: Put the message as WhatsApp sent it into its event as `payload.raw`, in the same JSON that `messages.raw` gives, where bytes are base64. Missing when `messages.raw` has nothing for it either.
        event_in_address: Put the name of the event behind the address, such as `/messages-upsert`. Only with the form of Evolution API.
        events: Event names, or `message.*` for a group of them. Empty means every event but `message.sent`, so that a bot that answers everything never answers itself.
        form: Whose form the events have. With `evolution_api` a receiver that was written for Evolution API goes on without a change, and `events` takes its names, such as `MESSAGES_UPSERT`. With `waha` the same goes for WAHA and names such as `message.any`, with `openwa` for OpenWA and names such as `message.received`, and with `wuzapi` or `wuzapi_json` for WuzAPI and names such as `ReadReceipt`. With `google_sheets` every message that came or went is a row in your Google Sheet: `url` is the address of the script in it and `secret` the key in that script.
        headers: Extra headers for the receiver, such as an authorization.
        kinds: Only messages of these kinds, such as `text` or `image`. Empty means every kind. Other events are not affected.
        once: Take one event and no more, for a program that asks something and waits for the answer. The webhook is gone when that event was delivered or given up.
        pause_after_failures: Pause this webhook by itself when this many events in a row could not be delivered. Zero never does. What comes meanwhile waits for up to a week, and one event is tried again at least every five minutes. When it is taken, all go on in their order. Saving the webhook, for example with `paused: false`, lets them go on at once.
        paused: The webhook stays and gets nothing.
        retries: How many times an event is sent again when the receiver does not take it. Zero means one try and no more. Left out, it is ten times within about a day.
        retry_same_wait: Wait equally long before every new try: `retry_wait_seconds`, or five seconds without it.
        retry_wait_seconds: Seconds before the second try. Each later wait is twice as long as the one before, up to eight hours. Left out, the waits go from five seconds to eight hours.
        secret: Signs every request. The server's own secret is used when you leave it out.
        skip_channels: Nothing from channels.
        skip_direct: Leave out chats with one person.
        skip_groups: Nothing from groups.
        skip_own: Leave out what this number sent itself.
        skip_statuses: No statuses of contacts.
        until: Gone after this moment, in Unix seconds.
        url: Where to send the events. Several addresses are separated by commas. A queue server can stand here too: `amqp://user:password@host/vhost?queue=name` for RabbitMQ, `nats://host/subject`, `kafka://host/topic`, `sqs://key:secret@sqs.region.amazonaws.com/account/queue` or `pusher://key:secret@host/app`. Its password is shown as `***`, and stays as it is when you save it that way.
        """
        return self._gateway.call("POST", "/v1/webhooks", locals())

    def delete(self, *, id: str, idempotency_key: str | None = None) -> Done:
        """Remove a webhook.

        id: The id of the webhook, from `webhooks.list`.
        """
        return self._gateway.call("DELETE", "/v1/webhooks/{id}", locals())

    def deliveries(self, *, id: str, before: int | None = UNSET, delivery: int | None = UNSET, limit: int | None = UNSET, state: str | None = UNSET) -> List[Delivery]:
        """List what was sent to a webhook and how the receiver answered, newest first.

        id: The id of the webhook, from `webhooks.list`.
        before: Continue before the `id` of the last one you have.
        delivery: Only the delivery with this `id`, and with it its tries.
        limit: 1 to 200, 50 when left out.
        state: `delivered`, `waiting` or `failed`.
        """
        return self._gateway.call("GET", "/v1/webhooks/{id}/deliveries", locals())

    def get(self, *, id: str) -> Webhook:
        """Read one webhook.

        id: The id of the webhook, from `webhooks.list`.
        """
        return self._gateway.call("GET", "/v1/webhooks/{id}", locals())

    def list(self, *, device: str | None = UNSET) -> List[Webhook]:
        """List the webhooks.

        device: Only the webhooks of this device.
        """
        return self._gateway.call("GET", "/v1/webhooks", locals())

    def resend(self, *, id: int, idempotency_key: str | None = None) -> Resent:
        """Send one delivery again.

        id: The id of the webhook that should get the events again.
        """
        return self._gateway.call("POST", "/v1/deliveries/{id}/resend", locals())

    def resend_failed(self, *, id: str, events: List[str] = UNSET, since: int | None = UNSET, until: int | None = UNSET, idempotency_key: str | None = None) -> Resent:
        """Send everything again that a webhook did not accept yet, or everything that happened since a moment.

        id: The id of the webhook, from `webhooks.list`.
        events: Only these events, such as `message`.
        since: Unix seconds. Everything since then goes out once more, also what was accepted. Without it, only what failed.
        until: Unix seconds. Now, when it is left out.
        """
        return self._gateway.call("POST", "/v1/webhooks/{id}/resend", locals())

    def sheet_script(self, *, idempotency_key: str | None = None) -> SheetScript:
        """Make the script for a Google Sheet, with a new key in it. The key is the secret of its webhook."""
        return self._gateway.call("POST", "/v1/webhooks/google-sheets-script", locals())

    def test(self, *, id: str, idempotency_key: str | None = None) -> Tested:
        """Send a sample event now and read what the receiver answered.

        id: The id of the webhook, from `webhooks.list`.
        """
        return self._gateway.call("POST", "/v1/webhooks/{id}/test", locals())

    def update(self, *, id: str, accept_invalid_certificate: bool = UNSET, chats: List[str] = UNSET, collect_seconds: int = UNSET, embed_files_mb: int = UNSET, embed_raw: bool = UNSET, event_in_address: bool = UNSET, events: List[str] = UNSET, form: Literal["wavepost", "evolution_api", "waha", "openwa"] | Literal["wuzapi"] | Literal["wuzapi_json"] | Literal["google_sheets"] = UNSET, headers: Dict[str, str] = UNSET, kinds: List[str] = UNSET, once: bool = UNSET, pause_after_failures: int = UNSET, paused: bool = UNSET, retries: int | None = UNSET, retry_same_wait: bool = UNSET, retry_wait_seconds: int | None = UNSET, secret: str | None = UNSET, skip_channels: bool = UNSET, skip_direct: bool = UNSET, skip_groups: bool = UNSET, skip_own: bool = UNSET, skip_statuses: bool = UNSET, until: int | None = UNSET, url: str = UNSET, idempotency_key: str | None = None) -> Webhook:
        """Change a webhook. Only the fields you send change. A new url clears the secret and headers unless you send them too.

        accept_invalid_certificate: Accept a certificate that cannot be verified. Only for a receiver on your own network.
        chats: Only events of these chats. Empty means every chat.
        collect_seconds: Wait this many seconds after a message for more of the same chat, and give them in one event. Its `payload` is the first message, and `payload.messages` holds all of them. After a minute the event goes out in any case.
        embed_files_mb: Put the file of a message into its event as base64 when it is at most this many megabytes. Zero puts in none.
        embed_raw: Put the message as WhatsApp sent it into its event as `payload.raw`, in the same JSON that `messages.raw` gives, where bytes are base64. Missing when `messages.raw` has nothing for it either.
        event_in_address: Put the name of the event behind the address, such as `/messages-upsert`. Only with the form of Evolution API.
        events: Event names, or `message.*` for a group of them. Empty means every event but `message.sent`, so that a bot that answers everything never answers itself.
        form: Whose form the events have. With `evolution_api` a receiver that was written for Evolution API goes on without a change, and `events` takes its names, such as `MESSAGES_UPSERT`. With `waha` the same goes for WAHA and names such as `message.any`, with `openwa` for OpenWA and names such as `message.received`, and with `wuzapi` or `wuzapi_json` for WuzAPI and names such as `ReadReceipt`. With `google_sheets` every message that came or went is a row in your Google Sheet: `url` is the address of the script in it and `secret` the key in that script.
        headers: Extra headers for the receiver, such as an authorization.
        kinds: Only messages of these kinds, such as `text` or `image`. Empty means every kind. Other events are not affected.
        once: Take one event and no more, for a program that asks something and waits for the answer. The webhook is gone when that event was delivered or given up.
        pause_after_failures: Pause this webhook by itself when this many events in a row could not be delivered. Zero never does. What comes meanwhile waits for up to a week, and one event is tried again at least every five minutes. When it is taken, all go on in their order. Saving the webhook, for example with `paused: false`, lets them go on at once.
        paused: The webhook stays and gets nothing.
        retries: How many times an event is sent again when the receiver does not take it. Zero means one try and no more. Left out, it is ten times within about a day.
        retry_same_wait: Wait equally long before every new try: `retry_wait_seconds`, or five seconds without it.
        retry_wait_seconds: Seconds before the second try. Each later wait is twice as long as the one before, up to eight hours. Left out, the waits go from five seconds to eight hours.
        secret: Signs every request. The server's own secret is used when you leave it out.
        skip_channels: Nothing from channels.
        skip_direct: Leave out chats with one person.
        skip_groups: Nothing from groups.
        skip_own: Leave out what this number sent itself.
        skip_statuses: No statuses of contacts.
        until: Gone after this moment, in Unix seconds.
        url: Where to send the events. Several addresses are separated by commas. A queue server can stand here too: `amqp://user:password@host/vhost?queue=name` for RabbitMQ, `nats://host/subject`, `kafka://host/topic`, `sqs://key:secret@sqs.region.amazonaws.com/account/queue` or `pusher://key:secret@host/app`. Its password is shown as `***`, and stays as it is when you save it that way.
        """
        return self._gateway.call("PATCH", "/v1/webhooks/{id}", locals())


class WhatsappApi(Methods):
    def bots(self, *, device: str) -> List[WhatsAppBot]:
        """List the AI bots that WhatsApp itself offers.

        device: The id of a device, or `default` for the only one there is.
        """
        return self._gateway.call("GET", "/v1/devices/{device}/whatsapp/bots", locals())

    def node(self, *, device: str, node: Node, idempotency_key: str | None = None) -> NodeAnswer:
        """Send a piece of WhatsApp's own protocol. For an `iq` the answer comes back.

        device: The id of a device, or `default` for the only one there is.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/whatsapp/node", locals())

    def query(self, *, device: str, document: str, name: str | None = UNSET, variables: Any = UNSET, idempotency_key: str | None = None) -> Any:
        """Ask WhatsApp a question by the number of its document, or change something with it.

        device: The id of a device, or `default` for the only one there is.
        document: The number of the document, such as `9926858900719341`.
        name: What the document is called.
        variables: What the document asks for, as JSON.
        """
        return self._gateway.call("POST", "/v1/devices/{device}/whatsapp/query", locals())


class Api:
    def __init__(self, gateway: Gateway) -> None:
        self.blasts = BlastsApi(gateway)
        self.bots = BotsApi(gateway)
        self.business = BusinessApi(gateway)
        self.calls = CallsApi(gateway)
        self.channels = ChannelsApi(gateway)
        self.chats = ChatsApi(gateway)
        self.chatwoot = ChatwootApi(gateway)
        self.cloud = CloudApi(gateway)
        self.codes = CodesApi(gateway)
        self.communities = CommunitiesApi(gateway)
        self.contacts = ContactsApi(gateway)
        self.devices = DevicesApi(gateway)
        self.events = EventsApi(gateway)
        self.follow_ups = FollowUpsApi(gateway)
        self.groups = GroupsApi(gateway)
        self.incoming = IncomingApi(gateway)
        self.keys = KeysApi(gateway)
        self.labels = LabelsApi(gateway)
        self.media = MediaApi(gateway)
        self.messages = MessagesApi(gateway)
        self.opt_outs = OptOutsApi(gateway)
        self.plugins = PluginsApi(gateway)
        self.privacy = PrivacyApi(gateway)
        self.profile = ProfileApi(gateway)
        self.proxies = ProxiesApi(gateway)
        self.quick_replies = QuickRepliesApi(gateway)
        self.relay = RelayApi(gateway)
        self.rules = RulesApi(gateway)
        self.schedules = SchedulesApi(gateway)
        self.server = ServerApi(gateway)
        self.speech = SpeechApi(gateway)
        self.status = StatusApi(gateway)
        self.templates = TemplatesApi(gateway)
        self.webhooks = WebhooksApi(gateway)
        self.whatsapp = WhatsappApi(gateway)
