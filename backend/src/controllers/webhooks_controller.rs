use actix_web::{HttpRequest, HttpResponse, post, web};

use crate::repositories::container::AppContainer;

/// Handle Stripe webhook events.
///
/// Stripe sends signed webhook events to this endpoint. The
/// `StripeWebhookVerifier` middleware validates the `Stripe-Signature`
/// header and, if valid, sets the `stripe-event-type` header before
/// forwarding the request here.
///
/// # Idempotency
/// Each Stripe event carries a unique `id` (e.g. `evt_...`). The handler
/// logs it to the audit log for replay tracking. Implement deduplication
/// against this `id` before processing business logic.
///
/// # Business Logic
/// Currently logs all events to the audit log. Extend the `match` block
/// to process `checkout.session.completed`, `invoice.paid`, etc.
#[utoipa::path(
    post,
    path = "/api/v1/webhooks/stripe",
    tag = "webhooks",
    request_body(
        content = String,
        content_type = "application/json",
        description = "Raw Stripe event payload (signature verified by middleware)"
    ),
    responses(
        (status = 200, description = "Webhook accepted"),
        (status = 400, description = "Invalid payload (UTF-8 or JSON parse failure)")
    )
)]
#[post("/stripe")]
pub async fn stripe_webhook(
    req: HttpRequest,
    payload: web::Bytes,
    container: web::Data<AppContainer>,
) -> HttpResponse {
    // Parse the event type from the header (set by StripeWebhookVerifier)
    let event_type = req
        .headers()
        .get("stripe-event-type")
        .and_then(|h| h.to_str().ok())
        .unwrap_or("unknown");

    // Parse the webhook payload
    let payload_str = match std::str::from_utf8(&payload) {
        Ok(s) => s,
        Err(_) => {
            tracing::warn!(
                event = "stripe_webhook.invalid_payload",
                "Failed to parse webhook payload as UTF-8"
            );
            return HttpResponse::BadRequest().json(serde_json::json!({
                "error": t!("webhooks.stripe.invalid_payload").into_owned()
            }));
        },
    };

    let payload_json: serde_json::Value = match serde_json::from_str(payload_str) {
        Ok(v) => v,
        Err(e) => {
            tracing::warn!(
                event = "stripe_webhook.invalid_json",
                error = %e,
                "Failed to parse webhook payload as JSON"
            );
            return HttpResponse::BadRequest().json(serde_json::json!({
                "error": t!("webhooks.stripe.invalid_json").into_owned()
            }));
        },
    };

    // Extract event ID for idempotency
    let event_id = payload_json
        .get("id")
        .and_then(|v| v.as_str())
        .unwrap_or("unknown");

    // Idempotency: claim the event atomically; the loser is a duplicate.
    // A claim failure refuses the event (500) so the provider retries
    // instead of processing it twice or not at all.
    let idempotency_key = format!("webhook:stripe:{}", event_id);
    let claimed = match container
        .cache
        .set_with_ttl_if_absent(
            &idempotency_key,
            &true,
            std::time::Duration::from_secs(86_400),
        )
        .await
    {
        Ok(claimed) => claimed,
        Err(error) => {
            tracing::error!(
                event = "stripe_webhook.idempotency_unavailable",
                error = %error,
                "idempotency claim failed; refusing the event so the provider retries"
            );
            return HttpResponse::InternalServerError().json(serde_json::json!({
                "received": false,
                "error": "idempotency_unavailable",
                "event_id": event_id
            }));
        },
    };
    if !claimed {
        tracing::info!(
            event = "stripe_webhook.duplicate",
            event_id = %event_id,
            "Stripe webhook already processed; skipping"
        );
        return HttpResponse::Ok().json(serde_json::json!({
            "received": true,
            "duplicate": true,
            "event_id": event_id
        }));
    }

    // Log the webhook event to audit log
    let audit_log = crate::models::audit_log::NewAuditLog {
        actor_user_id: None,
        actor_role_snapshot: Some("system:stripe".to_string()),
        action: format!("webhook.{}", event_type),
        resource_type: "payment".to_string(),
        resource_id: None,
        ip_address: None,
        user_agent: req
            .headers()
            .get("user-agent")
            .and_then(|h| h.to_str().ok())
            .map(|s| s.to_string()),
        request_id: None,
        changes: serde_json::json!({
            "event_id": event_id,
            "event_type": event_type,
        }),
        metadata: payload_json.clone(),
        prev_hash: None,
        hash: String::new(),
        anchor_hmac: None,
    };

    if let Err(e) = container.domain_audit_logs.create(&audit_log).await {
        tracing::error!(
            event = "stripe_webhook.audit_log_failed",
            error = %e,
            "Failed to create audit log for webhook event"
        );
    }

    // Process event based on type
    match event_type {
        "checkout.session.completed" => {
            tracing::info!(
                event = "stripe_webhook.session_completed",
                event_id = %event_id,
                "Stripe checkout session completed"
            );
            // TODO: Implement actual business logic
            // - Extract customer email from payload
            // - Find or create user
            // - Create subscription record
            // - Send welcome email
        },
        "invoice.paid" => {
            tracing::info!(
                event = "stripe_webhook.invoice_paid",
                event_id = %event_id,
                "Stripe invoice paid"
            );
            // TODO: Implement actual business logic
            // - Update subscription status to active
            // - Extend user access period
        },
        "invoice.payment_failed" => {
            tracing::warn!(
                event = "stripe_webhook.payment_failed",
                event_id = %event_id,
                "Stripe payment failed"
            );
            // TODO: Implement actual business logic
            // - Mark subscription as past_due
            // - Send payment failure notification
            // - Retry payment or suspend access
        },
        "customer.subscription.updated" => {
            tracing::info!(
                event = "stripe_webhook.subscription_updated",
                event_id = %event_id,
                "Stripe subscription updated"
            );
            // TODO: Implement actual business logic
            // - Update subscription plan/period
            // - Sync features/limits
        },
        "customer.subscription.deleted" => {
            tracing::info!(
                event = "stripe_webhook.subscription_deleted",
                event_id = %event_id,
                "Stripe subscription cancelled"
            );
            // TODO: Implement actual business logic
            // - Mark subscription as cancelled
            // - Revoke access
            // - Send cancellation email
        },
        _ => {
            tracing::info!(
                event = "stripe_webhook.unhandled_event",
                event_id = %event_id,
                event_type = %event_type,
                "Unhandled Stripe webhook event type"
            );
        },
    }

    HttpResponse::Ok().json(serde_json::json!({
        "received": true,
        "event_type": event_type
    }))
}

/// Handle Pix webhook events (Brazilian instant payment system)
///
/// Pix webhooks may have different verification mechanisms depending on
/// the payment provider (e.g., Mercado Pago, PagSeguro, Gerencianet).
///
/// # Business Logic
/// Currently logs all events for audit purposes. Extend the implementation
/// to process actual payment confirmations.
#[utoipa::path(
    post,
    path = "/api/v1/webhooks/pix",
    tag = "webhooks",
    request_body(
        content = String,
        content_type = "application/json",
        description = "Raw Pix event payload"
    ),
    responses(
        (status = 200, description = "Webhook accepted"),
        (status = 400, description = "Invalid payload (UTF-8 or JSON parse failure)")
    )
)]
#[post("/pix")]
pub async fn pix_webhook(
    req: HttpRequest,
    payload: web::Bytes,
    container: web::Data<AppContainer>,
) -> HttpResponse {
    // Parse the webhook payload
    let payload_str = match std::str::from_utf8(&payload) {
        Ok(s) => s,
        Err(_) => {
            tracing::warn!(
                event = "pix_webhook.invalid_payload",
                "Failed to parse Pix webhook payload as UTF-8"
            );
            return HttpResponse::BadRequest().json(serde_json::json!({
                "error": t!("webhooks.pix.invalid_payload").into_owned()
            }));
        },
    };

    let payload_json: serde_json::Value = match serde_json::from_str(payload_str) {
        Ok(v) => v,
        Err(e) => {
            tracing::warn!(
                event = "pix_webhook.invalid_json",
                error = %e,
                "Failed to parse Pix webhook payload as JSON"
            );
            return HttpResponse::BadRequest().json(serde_json::json!({
                "error": t!("webhooks.pix.invalid_json").into_owned()
            }));
        },
    };

    // Extract transaction ID for idempotency
    let transaction_id = payload_json
        .get("txid")
        .or_else(|| payload_json.get("transaction_id"))
        .and_then(|v| v.as_str())
        .unwrap_or("unknown");

    // Determine event type from payload
    let event_type = payload_json
        .get("event")
        .or_else(|| payload_json.get("type"))
        .and_then(|v| v.as_str())
        .unwrap_or("pix.received");

    // Idempotency: claim the event atomically; the loser is a duplicate.
    let idempotency_key = format!("webhook:pix:{}:{}", transaction_id, event_type);
    let claimed = match container
        .cache
        .set_with_ttl_if_absent(
            &idempotency_key,
            &true,
            std::time::Duration::from_secs(86_400),
        )
        .await
    {
        Ok(claimed) => claimed,
        Err(error) => {
            tracing::error!(
                event = "pix_webhook.idempotency_unavailable",
                error = %error,
                "idempotency claim failed; refusing the event so the provider retries"
            );
            return HttpResponse::InternalServerError().json(serde_json::json!({
                "received": false,
                "error": "idempotency_unavailable",
                "transaction_id": transaction_id
            }));
        },
    };
    if !claimed {
        tracing::info!(
            event = "pix_webhook.duplicate",
            transaction_id = %transaction_id,
            "Pix webhook already processed; skipping"
        );
        return HttpResponse::Ok().json(serde_json::json!({
            "received": true,
            "duplicate": true,
            "transaction_id": transaction_id
        }));
    }

    // Log the webhook event to audit log
    let audit_log = crate::models::audit_log::NewAuditLog {
        actor_user_id: None,
        actor_role_snapshot: Some("system:pix".to_string()),
        action: format!("webhook.{}", event_type),
        resource_type: "payment".to_string(),
        resource_id: None,
        ip_address: None,
        user_agent: req
            .headers()
            .get("user-agent")
            .and_then(|h| h.to_str().ok())
            .map(|s| s.to_string()),
        request_id: None,
        changes: serde_json::json!({
            "transaction_id": transaction_id,
            "event_type": event_type,
        }),
        metadata: payload_json.clone(),
        prev_hash: None,
        hash: String::new(),
        anchor_hmac: None,
    };

    if let Err(e) = container.domain_audit_logs.create(&audit_log).await {
        tracing::error!(
            event = "pix_webhook.audit_log_failed",
            error = %e,
            "Failed to create audit log for Pix webhook event"
        );
    }

    // Process Pix payment event. The manual Pix flow stores the order pickup
    // code as the payment gateway_reference/txid, so a received event confirms
    // the same core used by the administrative endpoint. Unknown txids (for
    // example PSP charges unrelated to an order) are logged, not rejected.
    match event_type {
        "pix.received" | "payment.received" => {
            let amount_cents = extract_pix_amount_cents(&payload_json);
            match container
                .order_service
                .confirm_pix_by_txid(transaction_id, amount_cents)
                .await
            {
                Ok(order) => tracing::info!(
                    event = "pix_webhook.payment_confirmed",
                    transaction_id = %transaction_id,
                    order_id = %order.id,
                    "Pix payment matched an order and confirmed it"
                ),
                Err(error) => tracing::warn!(
                    event = "pix_webhook.confirmation_skipped",
                    transaction_id = %transaction_id,
                    error = %error,
                    "Pix event did not confirm an order; administrative confirmation remains available"
                ),
            }
        },
        "pix.refund" | "payment.refunded" => {
            tracing::info!(
                event = "pix_webhook.payment_refunded",
                transaction_id = %transaction_id,
                "Pix refund event recorded; refund processing is handled by finance"
            );
        },
        _ => {
            tracing::info!(
                event = "pix_webhook.unhandled_event",
                transaction_id = %transaction_id,
                event_type = %event_type,
                "Unhandled Pix webhook event type"
            );
        },
    }

    HttpResponse::Ok().json(serde_json::json!({
        "received": true,
        "transaction_id": transaction_id
    }))
}

pub fn stripe_config(cfg: &mut web::ServiceConfig) {
    cfg.service(stripe_webhook);
}

/// Extracts the paid amount in cents from the loose Pix/PSP payload shapes:
/// an explicit `amount_cents` integer, a decimal string (`"24.00"`), a JSON
/// decimal number or an integer already expressed in cents. Returns `None`
/// when the provider omits the amount; confirmation then skips the check.
fn extract_pix_amount_cents(payload: &serde_json::Value) -> Option<i64> {
    if let Some(cents) = payload.get("amount_cents").and_then(|value| value.as_i64()) {
        return Some(cents);
    }
    let amount = payload.get("amount")?;
    if let Some(text) = amount.as_str() {
        return decimal_reais_to_cents(text);
    }
    if let Some(cents) = amount.as_i64() {
        return Some(cents);
    }
    decimal_reais_to_cents(&amount.to_string())
}

/// Parses a decimal Reais value without floating point: the integer part is
/// multiplied by 100 and the first two fractional digits are kept.
fn decimal_reais_to_cents(text: &str) -> Option<i64> {
    let trimmed = text.trim();
    let (whole, fraction) = match trimmed.split_once('.') {
        Some(parts) => parts,
        None => return trimmed.parse::<i64>().ok().map(|reais| reais * 100),
    };
    let whole_cents = whole.parse::<i64>().ok()? * 100;
    let fraction = format!("{fraction:0<2}");
    let fractional_cents = fraction.get(..2)?.parse::<i64>().ok()?;
    Some(whole_cents + fractional_cents)
}

pub fn pix_config(cfg: &mut web::ServiceConfig) {
    cfg.service(pix_webhook);
}

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(stripe_webhook).service(pix_webhook);
}

#[cfg(test)]
pub fn test_config(cfg: &mut web::ServiceConfig) {
    cfg.service(web::scope("/webhooks").configure(config));
}

#[cfg(test)]
mod tests {
    use super::{decimal_reais_to_cents, extract_pix_amount_cents};
    use serde_json::json;

    #[test]
    fn prefers_an_explicit_amount_cents_integer() {
        let payload = json!({ "amount_cents": 2400, "amount": "99.99" });
        assert_eq!(extract_pix_amount_cents(&payload), Some(2400));
    }

    #[test]
    fn parses_a_decimal_reais_string() {
        let payload = json!({ "amount": "24.00" });
        assert_eq!(extract_pix_amount_cents(&payload), Some(2400));
    }

    #[test]
    fn treats_a_dotless_integer_string_as_reais() {
        let payload = json!({ "amount": "24" });
        assert_eq!(extract_pix_amount_cents(&payload), Some(2400));
    }

    #[test]
    fn parses_a_json_decimal_number() {
        let payload = json!({ "amount": 24.00 });
        assert_eq!(extract_pix_amount_cents(&payload), Some(2400));
    }

    #[test]
    fn pads_a_single_fraction_digit_to_cents() {
        // "24.5" is 24.50 reais, i.e. 2450 cents, not 2405.
        assert_eq!(decimal_reais_to_cents("24.5"), Some(2450));
    }

    #[test]
    fn truncates_beyond_two_fraction_digits() {
        assert_eq!(decimal_reais_to_cents("24.555"), Some(2455));
    }

    #[test]
    fn rejects_malformed_text() {
        assert_eq!(decimal_reais_to_cents("abc"), None);
        assert_eq!(decimal_reais_to_cents("24.xx"), None);
        let payload = json!({ "amount": "not-a-number" });
        assert_eq!(extract_pix_amount_cents(&payload), None);
    }

    #[test]
    fn returns_none_when_the_provider_omits_the_amount() {
        let payload = json!({ "transaction_id": "tx-1" });
        assert_eq!(extract_pix_amount_cents(&payload), None);
    }
}
