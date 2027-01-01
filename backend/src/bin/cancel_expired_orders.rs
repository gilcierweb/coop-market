//! Cancel Expired Open Orders job.
//!
//! Orders reserve stock (and, for mutual credit, post a debit) at placement.
//! An order that stays Open past the configured TTL is abandoned: this job
//! cancels it through the same transactional core as a member cancellation,
//! returning stock, reversing credit and failing a pending Pix charge.
//!
//! Run periodically from the host cron, systemd timer or the compose
//! `maintenance` profile:
//!
//! ```sh
//! ORDER_OPEN_TTL_HOURS=24 cargo run --bin cancel_expired_orders
//! ```
//!
//! The TTL is configurable with `ORDER_OPEN_TTL_HOURS` (default 24).

use deadpool::managed::Pool;
use diesel_async::AsyncPgConnection;
use diesel_async::pooled_connection::AsyncDieselConnectionManager;

use backend::services::order_service::OrderService;
use backend::services::pix_brcode::PixSettings;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    dotenvy::dotenv().ok();

    let database_url = std::env::var("DATABASE_URL")?;
    let ttl_hours = std::env::var("ORDER_OPEN_TTL_HOURS")
        .ok()
        .and_then(|value| value.parse::<i64>().ok())
        .filter(|hours| *hours > 0)
        .unwrap_or(24);

    let manager = AsyncDieselConnectionManager::<AsyncPgConnection>::new(database_url);
    let pool: backend::DBPool = Pool::builder(manager).max_size(2).build()?;

    // The TTL path never builds a Pix payload, so empty Pix settings are safe.
    let order_service = OrderService::new(
        pool,
        PixSettings {
            key: String::new(),
            merchant_name: String::new(),
            merchant_city: String::new(),
        },
    );

    let cancelled = order_service
        .cancel_expired_open_orders(time::Duration::hours(ttl_hours))
        .await?;

    println!("cancel_expired_orders: ttl_hours={ttl_hours} cancelled_open_orders={cancelled}");
    Ok(())
}
