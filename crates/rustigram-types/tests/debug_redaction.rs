//! A payment provider token must never reach `Debug` output.
//!
//! An invoice sent as an inline result carries the token as a plain field, so a
//! bot that logs the result it is about to send would log the token with it.

use rustigram_types::inline::{InputInvoiceMessageContent, InputMessageContent};
use rustigram_types::payments::LabeledPrice;

const PROVIDER_TOKEN: &str = "123456:TEST:provider-token-for-tests";

/// An invoice with every field set, so that none can go missing unnoticed.
fn full_invoice() -> InputInvoiceMessageContent {
    InputInvoiceMessageContent {
        title: "Tea".to_owned(),
        description: "A glass of tea".to_owned(),
        payload: "order-1".to_owned(),
        provider_token: Some(PROVIDER_TOKEN.to_owned()),
        currency: "USD".to_owned(),
        prices: vec![LabeledPrice {
            label: "Tea".to_owned(),
            amount: 250,
        }],
        max_tip_amount: Some(500),
        suggested_tip_amounts: Some(vec![50, 100]),
        provider_data: Some("{}".to_owned()),
        photo_url: Some("https://example.com/tea.jpg".to_owned()),
        photo_size: Some(1024),
        photo_width: Some(640),
        photo_height: Some(480),
        need_name: Some(true),
        need_phone_number: Some(false),
        need_email: Some(true),
        need_shipping_address: Some(false),
        send_phone_number_to_provider: Some(true),
        send_email_to_provider: Some(false),
        is_flexible: Some(true),
    }
}

/// What [`full_invoice`] prints, given how its provider token prints.
fn printed_with(provider_token: &str) -> String {
    format!(
        "InputInvoiceMessageContent {{ title: \"Tea\", description: \"A glass of tea\", \
         payload: \"order-1\", provider_token: {provider_token}, currency: \"USD\", \
         prices: [LabeledPrice {{ label: \"Tea\", amount: 250 }}], \
         max_tip_amount: Some(500), suggested_tip_amounts: Some([50, 100]), \
         provider_data: Some(\"{{}}\"), photo_url: Some(\"https://example.com/tea.jpg\"), \
         photo_size: Some(1024), photo_width: Some(640), photo_height: Some(480), \
         need_name: Some(true), need_phone_number: Some(false), need_email: Some(true), \
         need_shipping_address: Some(false), send_phone_number_to_provider: Some(true), \
         send_email_to_provider: Some(false), is_flexible: Some(true) }}"
    )
}

/// The whole output is compared, so the other fields must still be there.
///
/// Whether a token is set must still show: Telegram Stars need none and every
/// other currency does, so a missing one is worth seeing in a log.
#[test]
fn an_invoice_prints_whether_a_provider_token_is_set_but_not_the_token() {
    let with_token = full_invoice();
    assert_eq!(
        format!("{with_token:?}"),
        printed_with("Some(\"[REDACTED]\")")
    );

    let without_token = InputInvoiceMessageContent {
        provider_token: None,
        ..full_invoice()
    };
    assert_eq!(format!("{without_token:?}"), printed_with("None"));
}

/// Inline results hold the invoice inside this enum, so that is how it is logged.
#[test]
fn message_content_holding_an_invoice_does_not_print_the_provider_token() {
    let content = InputMessageContent::Invoice(full_invoice());

    let printed = format!("{content:?}");

    assert!(
        !printed.contains(PROVIDER_TOKEN),
        "the provider token is in the output: {printed}"
    );
}
