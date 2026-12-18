"""Rust-native composable filters (off-GIL evaluation)."""

from . import gramrs as _ext

_filters = _ext.filters

Filter = _filters.Filter
all = _filters.all
animation = _filters.animation
audio = _filters.audio
callback_data = _filters.callback_data
caption = _filters.caption
channel = _filters.channel
chat = _filters.chat
command = _filters.command
contact = _filters.contact
create = _filters.create
dice = _filters.dice
document = _filters.document
forum = _filters.forum
forwarded = _filters.forwarded
group = _filters.group
incoming = _filters.incoming
location = _filters.location
me = _filters.me
media = _filters.media
mentioned = _filters.mentioned
outgoing = _filters.outgoing
photo = _filters.photo
poll = _filters.poll
private = _filters.private
regex = _filters.regex
reply = _filters.reply
service = _filters.service
sticker = _filters.sticker
text = _filters.text
topic = _filters.topic
user = _filters.user
video = _filters.video
video_note = _filters.video_note
voice = _filters.voice

__all__ = [
    "Filter",
    "all",
    "animation",
    "audio",
    "callback_data",
    "caption",
    "channel",
    "chat",
    "command",
    "contact",
    "create",
    "dice",
    "document",
    "forum",
    "forwarded",
    "group",
    "incoming",
    "location",
    "me",
    "media",
    "mentioned",
    "outgoing",
    "photo",
    "poll",
    "private",
    "regex",
    "reply",
    "service",
    "sticker",
    "text",
    "topic",
    "user",
    "video",
    "video_note",
    "voice",
]
