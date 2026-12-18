"""Lightweight Pyrogram-compatible StrEnum constants for GramRs."""

from enum import StrEnum


class ParseMode(StrEnum):
    DEFAULT = "default"
    HTML = "html"
    MARKDOWN = "markdown"
    DISABLED = "disabled"


class ChatAction(StrEnum):
    TYPING = "typing"
    UPLOAD_PHOTO = "upload_photo"
    RECORD_VIDEO = "record_video"
    UPLOAD_VIDEO = "upload_video"
    RECORD_AUDIO = "record_audio"
    UPLOAD_AUDIO = "upload_audio"
    UPLOAD_DOCUMENT = "upload_document"
    FIND_LOCATION = "find_location"
    RECORD_VIDEO_NOTE = "record_video_note"
    UPLOAD_VIDEO_NOTE = "upload_video_note"
    CHOOSE_STICKER = "choose_sticker"
    PLAYING = "playing"
    CANCEL = "cancel"


class ChatType(StrEnum):
    PRIVATE = "private"
    BOT = "bot"
    GROUP = "group"
    SUPERGROUP = "supergroup"
    CHANNEL = "channel"
    FORUM = "forum"


class ChatMemberStatus(StrEnum):
    OWNER = "owner"
    ADMINISTRATOR = "administrator"
    MEMBER = "member"
    RESTRICTED = "restricted"
    LEFT = "left"
    BANNED = "banned"


class ChatMembersFilter(StrEnum):
    RECENT = "recent"
    ADMINISTRATORS = "administrators"
    BANNED = "banned"
    RESTRICTED = "restricted"
    BOTS = "bots"
    SEARCH = "search"


class MessageMediaType(StrEnum):
    AUDIO = "audio"
    DOCUMENT = "document"
    PHOTO = "photo"
    STICKER = "sticker"
    VIDEO = "video"
    ANIMATION = "animation"
    VOICE = "voice"
    VIDEO_NOTE = "video_note"
    CONTACT = "contact"
    LOCATION = "location"
    VENUE = "venue"
    POLL = "poll"
    DICE = "dice"
    WEB_PAGE = "web_page"


class UserStatus(StrEnum):
    ONLINE = "online"
    OFFLINE = "offline"
    RECENTLY = "recently"
    LAST_WEEK = "last_week"
    LAST_MONTH = "last_month"
    LONG_AGO = "long_ago"


class SentCodeType(StrEnum):
    APP = "app"
    SMS = "sms"
    CALL = "call"
    FLASH_CALL = "flash_call"
    MISSED_CALL = "missed_call"
    EMAIL_CODE = "email_code"
    FRAGMENT_SMS = "fragment_sms"
    FIREBASE_SMS = "firebase_sms"


class NextCodeType(StrEnum):
    CALL = "call"
    FLASH_CALL = "flash_call"
    MISSED_CALL = "missed_call"
    SMS = "sms"
    FRAGMENT_SMS = "fragment_sms"
