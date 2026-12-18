#[derive(Clone, Debug, PartialEq)]
pub struct CollectibleInfo {
    pub purchase_date: i32,
    pub currency: String,
    pub amount: i64,
    pub crypto_currency: String,
    pub crypto_amount: i64,
    pub url: String,
}
impl crate::Identifiable for CollectibleInfo {
    const CONSTRUCTOR_ID: u32 = 0x6ebdff91;
}
impl crate::Serializable for CollectibleInfo {
    fn serialize(&self, buf: &mut Vec<u8>) {
        use crate::{Identifiable, Serializable};
        Self::CONSTRUCTOR_ID.serialize(buf);
        self.purchase_date.serialize(buf);
        self.currency.serialize(buf);
        self.amount.serialize(buf);
        self.crypto_currency.serialize(buf);
        self.crypto_amount.serialize(buf);
        self.url.serialize(buf);
    }
}
impl crate::Deserializable for CollectibleInfo {
    fn deserialize(buf: &mut crate::Cursor<'_>) -> Result<Self, crate::DeserializeError> {
        use crate::Deserializable;
        let purchase_date = <i32>::deserialize(buf)?;
        let currency = <String>::deserialize(buf)?;
        let amount = <i64>::deserialize(buf)?;
        let crypto_currency = <String>::deserialize(buf)?;
        let crypto_amount = <i64>::deserialize(buf)?;
        let url = <String>::deserialize(buf)?;
        Ok(Self {
            purchase_date,
            currency,
            amount,
            crypto_currency,
            crypto_amount,
            url,
        })
    }
}

