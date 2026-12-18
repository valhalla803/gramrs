"""Pyrogram-compatible Handler classes backed directly by GramRs's Rust Dispatcher."""

from __future__ import annotations

from typing import Any, Callable


class Handler:
    """Base handler wrapper for `client.add_handler(handler, group=0)`."""

    _kind: str = "message"

    def __init__(self, callback: Callable[..., Any], filters: Any = None):
        self.callback = callback
        self.filters = filters


class MessageHandler(Handler):
    _kind = "message"


class EditedMessageHandler(Handler):
    _kind = "edited_message"


class DeletedMessagesHandler(Handler):
    _kind = "deleted_messages"


class CallbackQueryHandler(Handler):
    _kind = "callback_query"


class InlineQueryHandler(Handler):
    _kind = "inline_query"


class ChosenInlineResultHandler(Handler):
    _kind = "chosen_inline_result"


class ChatMemberUpdatedHandler(Handler):
    _kind = "chat_member_updated"


class ChatJoinRequestHandler(Handler):
    _kind = "chat_join_request"


class MessageReactionHandler(Handler):
    _kind = "message_reaction"


class MessageReactionCountHandler(Handler):
    _kind = "message_reaction_count"


class PollHandler(Handler):
    _kind = "poll"


class PreCheckoutQueryHandler(Handler):
    _kind = "pre_checkout_query"


class ShippingQueryHandler(Handler):
    _kind = "shipping_query"


class BusinessConnectionHandler(Handler):
    _kind = "business_connection"


class BusinessMessageHandler(Handler):
    _kind = "business_message"


class EditedBusinessMessageHandler(Handler):
    _kind = "edited_business_message"


class DeletedBusinessMessagesHandler(Handler):
    _kind = "deleted_business_messages"


class StoryHandler(Handler):
    _kind = "story"


class ChatBoostHandler(Handler):
    _kind = "chat_boost"


class ConnectHandler(Handler):
    _kind = "connect"


class DisconnectHandler(Handler):
    _kind = "disconnect"


class RawUpdateHandler(Handler):
    _kind = "raw_update"


__all__ = [
    "BusinessConnectionHandler",
    "BusinessMessageHandler",
    "CallbackQueryHandler",
    "ChatBoostHandler",
    "ChatJoinRequestHandler",
    "ChatMemberUpdatedHandler",
    "ChosenInlineResultHandler",
    "ConnectHandler",
    "DeletedBusinessMessagesHandler",
    "DeletedMessagesHandler",
    "DisconnectHandler",
    "EditedBusinessMessageHandler",
    "EditedMessageHandler",
    "Handler",
    "InlineQueryHandler",
    "MessageHandler",
    "MessageReactionCountHandler",
    "MessageReactionHandler",
    "PollHandler",
    "PreCheckoutQueryHandler",
    "RawUpdateHandler",
    "ShippingQueryHandler",
    "StoryHandler",
]
