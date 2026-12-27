//! A bill: the products, the total, and the ways to pay it. Linked numbers and numbers of the official API send it in the
//! same form, which WhatsApp calls order details.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::core::ApiError;

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BillLine {
    pub name: String,
    /// For one piece.
    pub price: f64,
    /// Lower than the price, which is then shown crossed out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sale_price: Option<f64>,
    #[serde(default = "one")]
    pub quantity: u32,
    /// Your own code of the product.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
}

fn one() -> u32 {
    1
}

/// What a Pix key is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum PixKind {
    Cpf,
    Cnpj,
    Email,
    Phone,
    /// The random key that a bank gives.
    Random,
}

impl PixKind {
    const ALL: [(Self, &'static str); 5] = [
        (Self::Cpf, "CPF"),
        (Self::Cnpj, "CNPJ"),
        (Self::Email, "EMAIL"),
        (Self::Phone, "PHONE"),
        (Self::Random, "EVP"),
    ];

    fn word(self) -> &'static str {
        Self::ALL.iter().find(|(kind, _)| *kind == self).map_or("EVP", |(_, word)| word)
    }

    fn of(word: &str) -> Self {
        Self::ALL.iter().find(|(_, own)| *own == word).map_or(Self::Random, |(kind, _)| *kind)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PixKey {
    /// Who gets the money, as people see it.
    pub name: String,
    pub key: String,
    pub key_type: PixKind,
}

impl PixKey {
    pub fn check(&self) -> Result<(), ApiError> {
        required("pix.name", &self.name, 60)?;
        required("pix.key", &self.key, 200)
    }

    fn form(&self) -> Value {
        json!({ "merchant_name": self.name, "key": self.key, "key_type": self.key_type.word() })
    }

    fn read(form: &Value) -> Option<Self> {
        let get = |name: &str| form[name].as_str().map(str::to_owned);
        let key_type = PixKind::of(form["key_type"].as_str().unwrap_or_default());
        Some(Self { name: get("merchant_name")?, key: get("key")?, key_type })
    }

    /// The button that pays any amount with this key.
    pub fn button(&self) -> Value {
        let nothing = json!({ "value": 0, "offset": 100 });
        let item = json!({ "name": "", "amount": nothing, "quantity": 0, "sale_amount": nothing });
        json!({
            "currency": "BRL",
            "total_amount": nothing,
            "reference_id": &uuid::Uuid::new_v4().simple().to_string()[..12],
            "type": "physical-goods",
            "order": { "status": "pending", "subtotal": nothing, "order_type": "ORDER", "items": [item] },
            "payment_settings": [{ "type": "pix_static_code", "pix_static_code": self.form() }],
            "share_payment_status": false,
        })
    }

    pub fn of_button(params: &Value) -> Option<Self> {
        let ways = params["payment_settings"].as_array()?;
        ways.iter().find_map(|way| Self::read(way.get("pix_static_code")?))
    }
}

/// One way to pay a bill.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Pay {
    /// A Pix key. The person writes the amount.
    Pix(PixKey),
    /// A Pix code that holds the amount, made by your bank.
    PixCode { code: String, name: String, key: String, key_type: PixKind },
    /// A web page where people pay.
    Link { url: String },
    /// The number of a Brazilian boleto.
    Boleto { number: String },
    /// Any other way, in WhatsApp's own form of `payment_settings`, such as a payment gateway in India.
    Other { settings: Value },
}

impl Pay {
    fn form(&self) -> Value {
        match self {
            Self::Pix(key) => json!({ "type": "pix_static_code", "pix_static_code": key.form() }),
            Self::PixCode { code, name, key, key_type } => json!({
                "type": "pix_dynamic_code",
                "pix_dynamic_code": { "code": code, "merchant_name": name, "key": key, "key_type": key_type.word() },
            }),
            Self::Link { url } => json!({ "type": "payment_link", "payment_link": { "uri": url } }),
            Self::Boleto { number } => json!({ "type": "boleto", "boleto": { "digitable_line": number } }),
            Self::Other { settings } => settings.clone(),
        }
    }

    fn read(form: &Value) -> Self {
        let other = || Self::Other { settings: form.clone() };
        let text = |v: &Value| v.as_str().map(str::to_owned);
        match form["type"].as_str() {
            Some("pix_static_code") => PixKey::read(&form["pix_static_code"]).map_or_else(other, Self::Pix),
            Some("pix_dynamic_code") => {
                let pix = &form["pix_dynamic_code"];
                match (text(&pix["code"]), PixKey::read(pix)) {
                    (Some(code), Some(PixKey { name, key, key_type })) => Self::PixCode { code, name, key, key_type },
                    _ => other(),
                }
            }
            Some("payment_link") => text(&form["payment_link"]["uri"]).map_or_else(other, |url| Self::Link { url }),
            Some("boleto") => {
                text(&form["boleto"]["digitable_line"]).map_or_else(other, |number| Self::Boleto { number })
            }
            _ => other(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct Bill {
    /// Your own number of the order. `messages.send_order_status` names it again.
    pub reference: String,
    /// Three letters, such as `BRL`.
    pub currency: String,
    pub items: Vec<BillLine>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tax: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shipping: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub discount: Option<f64>,
    /// Nothing has to be delivered.
    #[serde(default)]
    pub digital: bool,
    /// The ways to pay. Without one the bill only shows what was ordered.
    #[serde(default)]
    pub pay: Vec<Pay>,
}

/// How far an order is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum OrderStep {
    Pending,
    Processing,
    PartiallyShipped,
    Shipped,
    Completed,
    Canceled,
}

fn wrong(text: impl Into<String>) -> ApiError {
    ApiError::new(400, "VALIDATION_ERROR", text)
}

fn required(field: &str, text: &str, most: usize) -> Result<(), ApiError> {
    if text.trim().is_empty() {
        return Err(wrong(format!("{field}: cannot be blank.")));
    }
    if text.chars().count() > most {
        return Err(wrong(format!("{field}: WhatsApp allows at most {most} characters.")));
    }
    Ok(())
}

pub fn currency(word: &str) -> Result<(), ApiError> {
    if word.len() == 3 && word.bytes().all(|b| b.is_ascii_alphabetic()) {
        return Ok(());
    }
    Err(wrong("currency: write it in three letters, such as BRL."))
}

fn cents(amount: f64) -> i64 {
    (amount * 100.0).round() as i64
}

fn money(cents: i64) -> Value {
    json!({ "value": cents, "offset": 100 })
}

fn amount(form: &Value) -> Option<f64> {
    let offset = form["offset"].as_f64().filter(|o| *o > 0.0).unwrap_or(100.0);
    form["value"].as_f64().map(|value| value / offset)
}

impl Bill {
    pub fn check(&self) -> Result<(), ApiError> {
        required("reference", &self.reference, 60)?;
        currency(&self.currency)?;
        if self.items.is_empty() || self.items.len() > 999 {
            return Err(wrong("items: give 1 to 999."));
        }
        for item in &self.items {
            required("items.name", &item.name, 60)?;
            let fine = |p: f64| p.is_finite() && p >= 0.0;
            if !fine(item.price) || !item.sale_price.is_none_or(fine) || item.quantity == 0 {
                return Err(wrong(format!("items: the price or the number of \"{}\" is not right.", item.name)));
            }
        }
        for (field, value) in [("tax", self.tax), ("shipping", self.shipping), ("discount", self.discount)] {
            if value.is_some_and(|v| !v.is_finite() || v < 0.0) {
                return Err(wrong(format!("{field}: this cannot be less than nothing.")));
            }
        }
        if self.total() < 0 {
            return Err(wrong("discount: it is more than the whole bill."));
        }
        for way in &self.pay {
            match way {
                Pay::Pix(key) => key.check()?,
                Pay::PixCode { code, .. } => required("pay.code", code, 1000)?,
                Pay::Link { url } if !url.starts_with("https://") => {
                    return Err(wrong("pay.url: give an address that starts with https://."));
                }
                Pay::Boleto { number } => required("pay.number", number, 60)?,
                _ => {}
            }
        }
        Ok(())
    }

    fn subtotal(&self) -> i64 {
        self.items.iter().map(|i| cents(i.sale_price.unwrap_or(i.price)) * i64::from(i.quantity)).sum()
    }

    /// In hundredths.
    fn total(&self) -> i64 {
        let of = |v: Option<f64>| v.map_or(0, cents);
        self.subtotal() + of(self.tax) + of(self.shipping) - of(self.discount)
    }

    /// What WhatsApp calls the parameters of `review_and_pay`.
    pub fn form(&self) -> Value {
        let items = self.items.iter().map(|i| {
            let mut one = json!({ "name": i.name, "amount": money(cents(i.price)), "quantity": i.quantity });
            one["retailer_id"] = json!(i.code.as_ref().unwrap_or(&i.name));
            if let Some(price) = i.sale_price {
                one["sale_amount"] = money(cents(price));
            }
            one
        });
        let mut order = json!({
            "status": "pending",
            "order_type": "ORDER",
            "items": items.collect::<Vec<_>>(),
            "subtotal": money(self.subtotal()),
            // WhatsApp wants the tax, also when there is none.
            "tax": money(self.tax.map_or(0, cents)),
        });
        for (name, value) in [("shipping", self.shipping), ("discount", self.discount)] {
            if let Some(value) = value {
                order[name] = money(cents(value));
            }
        }
        json!({
            "reference_id": self.reference,
            "type": if self.digital { "digital-goods" } else { "physical-goods" },
            "currency": self.currency.to_uppercase(),
            "total_amount": money(self.total()),
            "order": order,
            "payment_settings": self.pay.iter().map(Pay::form).collect::<Vec<_>>(),
        })
    }

    pub fn read(form: &Value) -> Option<Self> {
        let text = |v: &Value| v.as_str().map(str::to_owned);
        let order = &form["order"];
        let line = |i: &Value| {
            Some(BillLine {
                name: text(&i["name"])?,
                price: amount(&i["amount"])?,
                sale_price: amount(&i["sale_amount"]),
                quantity: i["quantity"].as_u64().and_then(|n| u32::try_from(n).ok()).unwrap_or(1),
                code: text(&i["retailer_id"]),
            })
        };
        Some(Self {
            reference: text(&form["reference_id"])?,
            currency: text(&form["currency"])?,
            items: order["items"].as_array()?.iter().filter_map(line).collect(),
            tax: amount(&order["tax"]).filter(|t| *t > 0.0),
            shipping: amount(&order["shipping"]),
            discount: amount(&order["discount"]),
            digital: form["type"] == "digital-goods",
            pay: form["payment_settings"].as_array().into_iter().flatten().map(Pay::read).collect(),
        })
    }
}

/// What WhatsApp calls the parameters of `review_order`.
pub fn status(reference: &str, step: OrderStep, note: Option<&String>) -> Value {
    let mut order = json!({ "status": step });
    if let Some(note) = note {
        order["description"] = json!(note);
    }
    json!({ "reference_id": reference, "order": order })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bill_adds_up_and_reads_back() {
        let bill: Bill = serde_json::from_value(json!({
            "reference": "A-7", "currency": "brl", "tax": 1.1, "shipping": 10, "discount": 5,
            "items": [
                { "name": "Mug", "price": 19.99, "sale_price": 15.5, "quantity": 2, "code": "mug" },
                { "name": "Tea", "price": 0.1, "quantity": 3 },
            ],
            "pay": [
                { "type": "pix", "name": "Shop", "key": "39580525000189", "key_type": "cnpj" },
                { "type": "link", "url": "https://pay.example/1" },
                { "type": "boleto", "number": "03399026944140000002628346101018898510000008848" },
                { "type": "other", "settings": { "type": "payment_gateway", "payment_gateway": { "type": "razorpay" } } },
            ],
        }))
        .unwrap();
        bill.check().unwrap();
        let form = bill.form();
        assert_eq!(form["order"]["subtotal"]["value"], 3130);
        assert_eq!(form["total_amount"], json!({ "value": 3740, "offset": 100 }));
        assert_eq!(form["payment_settings"][0]["pix_static_code"]["key_type"], "CNPJ");
        let again = Bill::read(&form).unwrap();
        assert_eq!((again.currency.as_str(), again.items.len(), again.pay.len()), ("BRL", 2, 4));
        assert_eq!(again.form(), form);
        let mut bad = bill.clone();
        bad.discount = Some(1000.0);
        assert!(bad.check().unwrap_err().message.contains("more than the whole bill"));
    }
}
