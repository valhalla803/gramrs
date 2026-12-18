#[derive(Clone, Debug, PartialEq)]
pub struct BoostsList {
    pub count: i32,
    pub boosts: Vec<crate::enums::Boost>,
    pub next_offset: Option<String>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for BoostsList {
    const CONSTRUCTOR_ID: u32 = 0x86f8613c;
}
impl crate::Serializable for BoostsList {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.next_offset.is_some() { _flag_flags |= 1 << 0; }
        (_flag_flags as i32).serialize(buf);
        self.count.serialize(buf);
        self.boosts.serialize(buf);
        if let Some(ref v) = self.next_offset { v.serialize(buf); }
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for BoostsList {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let count = <i32>::deserialize(buf)?;
        let boosts = <Vec<crate::enums::Boost>>::deserialize(buf)?;
        let next_offset = if (_flag_flags & (1 << 0)) != 0 { Some(<String>::deserialize(buf)?) } else { None };
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            count,
            boosts,
            next_offset,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct MyBoosts {
    pub my_boosts: Vec<crate::enums::MyBoost>,
    pub chats: Vec<crate::enums::Chat>,
    pub users: Vec<crate::enums::User>,
}
impl crate::Identifiable for MyBoosts {
    const CONSTRUCTOR_ID: u32 = 0x9ae228e2;
}
impl crate::Serializable for MyBoosts {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.my_boosts.serialize(buf);
        self.chats.serialize(buf);
        self.users.serialize(buf);
    }
}
impl crate::Deserializable for MyBoosts {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let my_boosts = <Vec<crate::enums::MyBoost>>::deserialize(buf)?;
        let chats = <Vec<crate::enums::Chat>>::deserialize(buf)?;
        let users = <Vec<crate::enums::User>>::deserialize(buf)?;
        Ok(Self {
            my_boosts,
            chats,
            users,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct BoostsStatus {
    pub my_boost: bool,
    pub level: i32,
    pub current_level_boosts: i32,
    pub boosts: i32,
    pub gift_boosts: Option<i32>,
    pub next_level_boosts: Option<i32>,
    pub premium_audience: Option<crate::enums::StatsPercentValue>,
    pub boost_url: String,
    pub prepaid_giveaways: Option<Vec<crate::enums::PrepaidGiveaway>>,
    pub my_boost_slots: Option<Vec<i32>>,
}
impl crate::Identifiable for BoostsStatus {
    const CONSTRUCTOR_ID: u32 = 0x4959427a;
}
impl crate::Serializable for BoostsStatus {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        let mut _flag_flags: u32 = 0;
        if self.my_boost { _flag_flags |= 1 << 2; }
        if self.gift_boosts.is_some() { _flag_flags |= 1 << 4; }
        if self.next_level_boosts.is_some() { _flag_flags |= 1 << 0; }
        if self.premium_audience.is_some() { _flag_flags |= 1 << 1; }
        if self.prepaid_giveaways.is_some() { _flag_flags |= 1 << 3; }
        if self.my_boost_slots.is_some() { _flag_flags |= 1 << 2; }
        (_flag_flags as i32).serialize(buf);
        self.level.serialize(buf);
        self.current_level_boosts.serialize(buf);
        self.boosts.serialize(buf);
        if let Some(ref v) = self.gift_boosts { v.serialize(buf); }
        if let Some(ref v) = self.next_level_boosts { v.serialize(buf); }
        if let Some(ref v) = self.premium_audience { v.serialize(buf); }
        self.boost_url.serialize(buf);
        if let Some(ref v) = self.prepaid_giveaways { v.serialize(buf); }
        if let Some(ref v) = self.my_boost_slots { v.serialize(buf); }
    }
}
impl crate::Deserializable for BoostsStatus {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let _flag_flags = i32::deserialize(buf)? as u32;
        let my_boost = (_flag_flags & (1 << 2)) != 0;
        let level = <i32>::deserialize(buf)?;
        let current_level_boosts = <i32>::deserialize(buf)?;
        let boosts = <i32>::deserialize(buf)?;
        let gift_boosts = if (_flag_flags & (1 << 4)) != 0 { Some(<i32>::deserialize(buf)?) } else { None };
        let next_level_boosts = if (_flag_flags & (1 << 0)) != 0 { Some(<i32>::deserialize(buf)?) } else { None };
        let premium_audience = if (_flag_flags & (1 << 1)) != 0 { Some(<crate::enums::StatsPercentValue>::deserialize(buf)?) } else { None };
        let boost_url = <String>::deserialize(buf)?;
        let prepaid_giveaways = if (_flag_flags & (1 << 3)) != 0 { Some(<Vec<crate::enums::PrepaidGiveaway>>::deserialize(buf)?) } else { None };
        let my_boost_slots = if (_flag_flags & (1 << 2)) != 0 { Some(<Vec<i32>>::deserialize(buf)?) } else { None };
        Ok(Self {
            my_boost,
            level,
            current_level_boosts,
            boosts,
            gift_boosts,
            next_level_boosts,
            premium_audience,
            boost_url,
            prepaid_giveaways,
            my_boost_slots,
        })
    }
}

