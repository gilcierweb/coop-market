use std::collections::HashMap;
use std::env;

use argon2::Argon2;
use argon2::password_hash::{PasswordHasher, SaltString};
use backend::config::AppConfig;
use backend::security::SecurityService;
use backend::services::email_service::EmailService;
use backend::services::rbac_catalog_service;

mod credentials;

use credentials::{
    SEED_PASSWORD_ENV_VAR, resolve_seed_admin_password, seed_environment_is_production_like,
};
use diesel::dsl::count_star;
use diesel::prelude::*;
use diesel::r2d2::{self, ConnectionManager};
use faker_rust::FakerConfig;
use faker_rust::name;
use ipnet::IpNet;
use time::OffsetDateTime;
use time::macros::date;
use uuid::Uuid;

use backend::models::capital_share::CapitalSharePaymentStatus;
use backend::models::financial_entry::FinancialEntryType;
use backend::models::kyc_document::KycDocumentType;
use backend::models::kyc_verification::KycStatus;
use backend::models::member::MemberStatus;
use backend::models::notification::{NotificationChannel, NotificationKind, NotificationStatus};
use backend::models::oauth_identity::OAuthProvider;
use backend::models::order::{OrderPaymentMethod, OrderStatus};
use backend::models::payment::{PaymentMethod, PaymentPurpose, PaymentStatus};
use backend::models::product::{ProductStatus, UnitOfMeasure};
use backend::models::purchase_request::PurchaseRequestStatus;
use backend::models::push_device::PushPlatform;
use backend::models::stock_movement::StockMovementType;
use backend::models::supplier::SupplierStatus;
use backend::models::supplier_quote::SupplierQuoteStatus;
use backend::models::surplus::{DistributionCriteria, SurplusStatus};
use backend::models::unit::UnitStatus;
use backend::utils::slug;

#[path = "../../db/schema.rs"]
mod schema;
type PgPool = r2d2::Pool<ConnectionManager<PgConnection>>;
type SeedResult<T> = Result<T, Box<dyn std::error::Error + Send + Sync>>;

#[derive(Debug, Clone)]
struct SeedUserData {
    first_name: String,
    last_name: String,
    full_name: String,
    nickname: String,
}

fn sanitize_seed_text(input: &str, fallback: &str, max_chars: usize) -> String {
    let sanitized = input
        .chars()
        .filter(|c| !c.is_control() || c.is_whitespace())
        .collect::<String>();
    let mut bounded = if sanitized.trim().is_empty() {
        fallback.to_string()
    } else {
        sanitized
    };

    if bounded.chars().count() > max_chars {
        bounded = bounded.chars().take(max_chars).collect::<String>();
    }

    if bounded.is_empty() {
        fallback.to_string()
    } else {
        bounded
    }
}

fn test_user_email(user_index: usize) -> String {
    if user_index == 1 {
        "admin@example.com".to_string()
    } else {
        format!("user{user_index:02}@example.com")
    }
}

/// The canonical rotation of the non admin seed users: every subject outside
/// the first holds one of these roles, taken from the catalog the migration
/// seeds. The seed never invents a role of its own.
const NON_ADMIN_ROTATION: [&str; 5] = ["manager", "editor", "viewer", "support", "customer"];

fn role_for(user_index: usize) -> &'static str {
    if user_index == 1 {
        "admin"
    } else {
        NON_ADMIN_ROTATION[(user_index - 2) % NON_ADMIN_ROTATION.len()]
    }
}

fn generate_user_data(user_index: usize) -> SeedUserData {
    if user_index == 1 {
        return SeedUserData {
            first_name: "Admin".to_string(),
            last_name: "User".to_string(),
            full_name: "Admin User".to_string(),
            nickname: "Admin".to_string(),
        };
    }

    let first_name = sanitize_seed_text(&name::first_name(), "Test", 255);
    let last_name = sanitize_seed_text(&name::last_name(), "User", 255);
    let full_name = sanitize_seed_text(&format!("{first_name} {last_name}"), "Test User", 255);

    SeedUserData {
        full_name,
        nickname: first_name.clone(),
        first_name,
        last_name,
    }
}

fn pool() -> SeedResult<PgPool> {
    let database_url = std::env::var("DATABASE_URL")?;
    let manager = ConnectionManager::<PgConnection>::new(database_url);
    Ok(r2d2::Pool::builder().max_size(4).build(manager)?)
}

/// Thin wrapper that re-exports the SecurityService so seed callers can use
/// the exact same email-protect pipeline as the runtime (normalize -> HMAC
/// blind index + AES-GCM encrypt). This eliminates drift between seed and
/// runtime hash outputs and prevents login failures caused by divergent
/// normalization rules.
fn build_security_service() -> SeedResult<SecurityService> {
    SecurityService::from_env().map_err(|e| format!("failed to build security service: {e}").into())
}

/// Send all test emails via the configured email transport.
/// Requires EMAIL_TRANSPORT=smtp and SMTP_URL set (e.g., for MailCatcher).
async fn send_test_emails() -> SeedResult<()> {
    // Load config from environment (respects EMAIL_TRANSPORT, SMTP_URL, FRONTEND_URL, etc.)
    let config = AppConfig::from_env().map_err(|e| format!("failed to load AppConfig: {e}"))?;

    // Check if email service is configured
    use backend::config::app_config::EmailTransportKind;
    if config.email_transport != EmailTransportKind::Smtp && config.resend_api_key.is_empty() {
        println!(
            "⚠️  Email service not configured. Set EMAIL_TRANSPORT=smtp and SMTP_URL for MailCatcher,"
        );
        println!("   or RESEND_API_KEY for Resend API.");
        return Ok(());
    }

    // Build email service
    let email_service = EmailService::new(&config);

    if !email_service.is_configured() {
        println!("⚠️  Email service not configured. Set EMAIL_TRANSPORT=smtp and SMTP_URL,");
        println!("   or RESEND_API_KEY for Resend API.");
        return Ok(());
    }

    let test_email = env::var("TEST_EMAIL").unwrap_or_else(|_| "test@example.com".to_string());
    let frontend_url = config.frontend_url.trim_end_matches('/');
    let magic_token = "test_magic_token_1234567890123456789012345678901234";
    let reset_token = "test_reset_token_1234567890123456789012345678901234";
    let confirm_token = "test_confirm_token_1234567890123456789012345678901234";

    println!("📧 Sending test emails to: {}", test_email);
    println!("   Transport: {:?}", email_service.transport_kind());
    println!("   Frontend URL: {}", frontend_url);

    // 1. Magic Link
    println!("\n1/5 Sending magic link email...");
    let magic_url = format!(
        "{}/auth/magic-link-verify?token={}",
        frontend_url, magic_token
    );
    email_service
        .send_magic_link_email(&test_email, &magic_url, "pt-BR")
        .await
        .map_err(|e| format!("magic link failed: {e}"))?;
    println!("   ✓ Magic link sent");

    // 2. Password Reset
    println!("\n2/5 Sending password reset email...");
    let reset_url = format!("{}/auth/reset-password?token={}", frontend_url, reset_token);
    email_service
        .send_password_reset_email(&test_email, &reset_url, "pt-BR")
        .await
        .map_err(|e| format!("password reset failed: {e}"))?;
    println!("   ✓ Password reset sent");

    // 3. Email Confirmation (Welcome)
    println!("\n3/5 Sending email confirmation (welcome) email...");
    let confirm_url = format!("{}/auth/confirm?token={}", frontend_url, confirm_token);
    email_service
        .send_confirmation_email(&test_email, &confirm_url, "pt-BR")
        .await
        .map_err(|e| format!("confirmation failed: {e}"))?;
    println!("   ✓ Confirmation sent");

    // 4. Password Changed Notification
    println!("\n4/5 Sending password changed notification...");
    email_service
        .send_password_changed_notification(&test_email, "pt-BR")
        .await
        .map_err(|e| format!("password changed failed: {e}"))?;
    println!("   ✓ Password changed notification sent");

    // 5. 2FA Setup
    println!("\n5/5 Sending 2FA setup email...");
    email_service
        .send_2fa_setup_email(&test_email, "pt-BR")
        .await
        .map_err(|e| format!("2fa setup failed: {e}"))?;
    println!("   ✓ 2FA setup sent");

    println!("\n✅ All test emails sent!");
    println!(
        "\n📬 Check MailCatcher at http://localhost:1080 (UI) or http://localhost:1025 (SMTP)"
    );
    println!("   Or check your email inbox if using Resend.");

    Ok(())
}

fn password_hash(password: &str) -> SeedResult<String> {
    let mut rng = rand::thread_rng();
    let salt = SaltString::generate(&mut rng);
    Ok(Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map_err(|e| format!("failed to hash password: {e}"))?
        .to_string())
}

/// Seeded subjects never carry a refresh token.
///
/// The old seed wrote the literal `seed-refresh-token-XX` into a column that
/// holds `hmac:<hex>` hashes at runtime. Nothing logs in with such a cookie,
/// but a predictable value in a credential column is one verification change
/// away from a session takeover, so the seed leaves the table alone: a real
/// login mints a proper token.
fn ensure_user(
    conn: &mut PgConnection,
    security: &SecurityService,
    user_index: usize,
    user_password: &str,
) -> SeedResult<Uuid> {
    use schema::users::dsl::*;

    let user_email = test_user_email(user_index);
    let protected = security
        .protect_email(&user_email)
        .map_err(|e| format!("failed to protect seed email: {e}"))?;
    let email_bidx = protected.blind_index;
    let email_enc = protected.encrypted;
    let key_version = protected.key_version;
    let pwd_hash = password_hash(user_password)?;

    let now = OffsetDateTime::now_utc();

    if let Some(existing_id) = users
        .filter(email_blind_index.eq(email_bidx.clone()))
        .select(id)
        .first::<Uuid>(conn)
        .optional()?
    {
        // Convergence covers the credential too: an existing subject's
        // password rotates to the configured seed password instead of
        // keeping whatever hash an earlier run (or a manual edit) left.
        diesel::update(users.filter(email_blind_index.eq(email_bidx)))
            .set((encrypted_password.eq(pwd_hash), updated_at.eq(now)))
            .execute(conn)?;
        return Ok(existing_id);
    }
    Ok(diesel::insert_into(users)
        .values((
            id.eq(Uuid::new_v4()),
            email_blind_index.eq(email_bidx),
            email_encrypted.eq(email_enc),
            encrypted_password.eq(pwd_hash),
            confirmed_at.eq(Some(now)),
            encryption_key_version.eq(key_version),
            created_at.eq(now),
            updated_at.eq(now),
        ))
        .returning(id)
        .get_result(conn)?)
}

fn ensure_profile(
    conn: &mut PgConnection,
    user_uuid: Uuid,
    _user_index: usize,
    user_data: &SeedUserData,
) -> SeedResult<Uuid> {
    use schema::profiles::dsl::*;

    if let Some(existing_id) = profiles
        .filter(user_id.eq(user_uuid))
        .select(id)
        .first::<Uuid>(conn)
        .optional()?
    {
        return Ok(existing_id);
    }

    let now = OffsetDateTime::now_utc();
    Ok(diesel::insert_into(profiles)
        .values((
            id.eq(Uuid::new_v4()),
            user_id.eq(user_uuid),
            first_name.eq(Some(user_data.first_name.clone())),
            last_name.eq(Some(user_data.last_name.clone())),
            full_name.eq(Some(user_data.full_name.clone())),
            nickname.eq(Some(user_data.nickname.clone())),
            bio.eq(Some("Seeded user profile".to_string())),
            avatar.eq(Some(format!(
                "https://api.dicebear.com/9.x/initials/svg?seed={}",
                user_data.full_name.replace(' ', "%20")
            ))),
            status.eq(true),
            social_network.eq(serde_json::json!({})),
            encryption_key_version.eq(1_i32),
            created_at.eq(now),
            updated_at.eq(now),
        ))
        .returning(id)
        .get_result(conn)?)
}

/// Converges the links of a seed user to the desired set.
///
/// The old seed only inserted, so a second run accumulated links: the broken
/// catalog of a previous run stayed in place and nobody could tell which roles
/// a subject really held. The link table has no second owner, so the links the
/// desired state does not name are removed and the missing ones inserted.
fn ensure_user_roles(conn: &mut PgConnection, user_uuid: Uuid, desired: &[Uuid]) -> SeedResult<()> {
    use schema::users_roles::dsl::*;

    let stored: Vec<Uuid> = users_roles
        .filter(user_id.eq(user_uuid))
        .select(role_id)
        .load::<Uuid>(conn)?;

    let stale: Vec<Uuid> = stored
        .iter()
        .copied()
        .filter(|stored_role| !desired.contains(stored_role))
        .collect();
    if !stale.is_empty() {
        diesel::delete(users_roles.filter(user_id.eq(user_uuid).and(role_id.eq_any(stale))))
            .execute(conn)?;
    }

    let missing: Vec<Uuid> = desired
        .iter()
        .copied()
        .filter(|desired_role| !stored.contains(desired_role))
        .collect();
    for role_uuid in missing {
        diesel::insert_into(users_roles)
            .values((user_id.eq(user_uuid), role_id.eq(role_uuid)))
            .execute(conn)?;
    }

    Ok(())
}

fn ensure_audit_log(
    conn: &mut PgConnection,
    user_uuid: Uuid,
    seed_index: usize,
) -> SeedResult<Uuid> {
    use schema::audit_logs::dsl::*;

    let request_uuid = Uuid::from_u128(10_000 + seed_index as u128);

    if let Some(existing_id) = audit_logs
        .filter(request_id.eq(Some(request_uuid)))
        .select(id)
        .first::<Uuid>(conn)
        .optional()?
    {
        return Ok(existing_id);
    }

    let now = OffsetDateTime::now_utc();
    Ok(diesel::insert_into(audit_logs)
        .values((
            id.eq(Uuid::new_v4()),
            actor_user_id.eq(Some(user_uuid)),
            actor_role_snapshot.eq(Some(if seed_index == 1 {
                "admin".to_string()
            } else {
                "user".to_string()
            })),
            action.eq("seed.create"),
            resource_type.eq("user"),
            resource_id.eq(Some(user_uuid)),
            ip_address.eq::<Option<IpNet>>(None),
            user_agent.eq(Some(format!("seed-runner/{seed_index:02}"))),
            request_id.eq(Some(request_uuid)),
            changes.eq(serde_json::json!({})),
            metadata.eq(serde_json::json!({ "seed": true, "index": seed_index })),
            created_at.eq(now),
        ))
        .returning(id)
        .get_result(conn)?)
}

fn print_counts(conn: &mut PgConnection) -> SeedResult<()> {
    use schema::audit_logs::table as audit_logs_table;
    use schema::capital_shares::table as capital_shares_table;
    use schema::categories::table as categories_table;
    use schema::credit_ledgers::table as credit_ledgers_table;
    use schema::financial_entries::table as financial_entries_table;
    use schema::kyc_documents::table as kyc_documents_table;
    use schema::kyc_verifications::table as kyc_verifications_table;
    use schema::members::table as members_table;
    use schema::notifications::table as notifications_table;
    use schema::oauth_identities::table as oauth_identities_table;
    use schema::order_items::table as order_items_table;
    use schema::orders::table as orders_table;
    use schema::payments::table as payments_table;
    use schema::products::table as products_table;
    use schema::profiles::table as profiles_table;
    use schema::purchase_request_items::table as purchase_request_items_table;
    use schema::purchase_requests::table as purchase_requests_table;
    use schema::push_devices::table as push_devices_table;
    use schema::refresh_tokens::table as refresh_tokens_table;
    use schema::roles::table as roles_table;
    use schema::stock_movements::table as stock_movements_table;
    use schema::supplier_quote_items::table as supplier_quote_items_table;
    use schema::supplier_quotes::table as supplier_quotes_table;
    use schema::supplier_users::table as supplier_users_table;
    use schema::suppliers::table as suppliers_table;
    use schema::surplus_distributions::table as surplus_distributions_table;
    use schema::surpluses::table as surpluses_table;
    use schema::units::table as units_table;
    use schema::users::table as users_table;
    use schema::users_roles::table as users_roles_table;

    let users_count: i64 = users_table.select(count_star()).first(conn)?;
    let roles_count: i64 = roles_table.select(count_star()).first(conn)?;
    let user_roles_count: i64 = users_roles_table.select(count_star()).first(conn)?;
    let profiles_count: i64 = profiles_table.select(count_star()).first(conn)?;
    let refresh_tokens_count: i64 = refresh_tokens_table.select(count_star()).first(conn)?;
    let audit_logs_count: i64 = audit_logs_table.select(count_star()).first(conn)?;
    let units_count: i64 = units_table.select(count_star()).first(conn)?;
    let categories_count: i64 = categories_table.select(count_star()).first(conn)?;
    let suppliers_count: i64 = suppliers_table.select(count_star()).first(conn)?;
    let supplier_users_count: i64 = supplier_users_table.select(count_star()).first(conn)?;
    let products_count: i64 = products_table.select(count_star()).first(conn)?;
    let members_count: i64 = members_table.select(count_star()).first(conn)?;
    let capital_shares_count: i64 = capital_shares_table.select(count_star()).first(conn)?;
    let credit_ledgers_count: i64 = credit_ledgers_table.select(count_star()).first(conn)?;
    let purchase_requests_count: i64 = purchase_requests_table.select(count_star()).first(conn)?;
    let purchase_request_items_count: i64 = purchase_request_items_table
        .select(count_star())
        .first(conn)?;
    let supplier_quotes_count: i64 = supplier_quotes_table.select(count_star()).first(conn)?;
    let supplier_quote_items_count: i64 = supplier_quote_items_table
        .select(count_star())
        .first(conn)?;
    let stock_movements_count: i64 = stock_movements_table.select(count_star()).first(conn)?;
    let orders_count: i64 = orders_table.select(count_star()).first(conn)?;
    let order_items_count: i64 = order_items_table.select(count_star()).first(conn)?;
    let payments_count: i64 = payments_table.select(count_star()).first(conn)?;
    let financial_entries_count: i64 = financial_entries_table.select(count_star()).first(conn)?;
    let surpluses_count: i64 = surpluses_table.select(count_star()).first(conn)?;
    let surplus_distributions_count: i64 = surplus_distributions_table
        .select(count_star())
        .first(conn)?;
    let kyc_verifications_count: i64 = kyc_verifications_table.select(count_star()).first(conn)?;
    let kyc_documents_count: i64 = kyc_documents_table.select(count_star()).first(conn)?;
    let notifications_count: i64 = notifications_table.select(count_star()).first(conn)?;
    let push_devices_count: i64 = push_devices_table.select(count_star()).first(conn)?;
    let oauth_identities_count: i64 = oauth_identities_table.select(count_star()).first(conn)?;

    println!("Record counts by table:");
    println!("users: {users_count}");
    println!("roles: {roles_count}");
    println!("users_roles: {user_roles_count}");
    println!("profiles: {profiles_count}");
    println!("refresh_tokens: {refresh_tokens_count}");
    println!("audit_logs: {audit_logs_count}");
    println!("units: {units_count}");
    println!("categories: {categories_count}");
    println!("suppliers: {suppliers_count}");
    println!("supplier_users: {supplier_users_count}");
    println!("products: {products_count}");
    println!("members: {members_count}");
    println!("capital_shares: {capital_shares_count}");
    println!("credit_ledgers: {credit_ledgers_count}");
    println!("purchase_requests: {purchase_requests_count}");
    println!("purchase_request_items: {purchase_request_items_count}");
    println!("supplier_quotes: {supplier_quotes_count}");
    println!("supplier_quote_items: {supplier_quote_items_count}");
    println!("stock_movements: {stock_movements_count}");
    println!("orders: {orders_count}");
    println!("order_items: {order_items_count}");
    println!("payments: {payments_count}");
    println!("financial_entries: {financial_entries_count}");
    println!("surpluses: {surpluses_count}");
    println!("surplus_distributions: {surplus_distributions_count}");
    println!("kyc_verifications: {kyc_verifications_count}");
    println!("kyc_documents: {kyc_documents_count}");
    println!("notifications: {notifications_count}");
    println!("push_devices: {push_devices_count}");
    println!("oauth_identities: {oauth_identities_count}");

    Ok(())
}

/// Prints the role names each seed user really holds, read back from the link
/// table. The old output printed a fixed `role=user`, which was false for every
/// subject the rotation had given another role.
fn print_seed_subjects(
    conn: &mut PgConnection,
    security: &SecurityService,
    password_notice: &str,
) -> SeedResult<()> {
    let mut blind_indexes: Vec<Vec<u8>> = Vec::with_capacity(100);
    for index in 1..=100 {
        blind_indexes.push(
            security
                .email_blind_index(&test_user_email(index))
                .map_err(|e| format!("failed to index the seed email: {e}"))?,
        );
    }

    let rows: Vec<(Vec<u8>, String)> = schema::users::table
        .inner_join(
            schema::users_roles::table.on(schema::users_roles::user_id.eq(schema::users::id)),
        )
        .inner_join(schema::roles::table.on(schema::roles::id.eq(schema::users_roles::role_id)))
        .select((schema::users::email_blind_index, schema::roles::name))
        .filter(schema::users::email_blind_index.eq_any(&blind_indexes))
        .load(conn)?;

    let mut roles_by_index: HashMap<usize, Vec<String>> = HashMap::new();
    for (blind_index, role_name) in rows {
        if let Some(index) = (1..=100).find(|index| {
            security
                .email_blind_index(&test_user_email(*index))
                .is_ok_and(|value| value == blind_index)
        }) {
            roles_by_index.entry(index).or_default().push(role_name);
        }
    }

    println!("\nTest users (password: {password_notice}):");
    for index in 1..=100 {
        let roles = roles_by_index
            .get(&index)
            .cloned()
            .unwrap_or_else(|| vec!["none".to_string()]);
        println!("- {} | role={}", test_user_email(index), roles.join(", "));
    }

    Ok(())
}

fn seed_domain(conn: &mut PgConnection, seeded_user_ids: &[Uuid]) -> SeedResult<()> {
    let admin_user_id = seeded_user_ids
        .first()
        .copied()
        .ok_or("seed requires at least one user")?;

    let unit_id = {
        use schema::units;
        let existing = units::table
            .filter(units::name.eq("Unidade Fortaleza"))
            .select(units::id)
            .first::<Uuid>(conn)
            .optional()?;
        if let Some(existing_id) = existing {
            existing_id
        } else {
            diesel::insert_into(units::table)
                .values((
                    units::name.eq("Unidade Fortaleza"),
                    units::city.eq("Fortaleza"),
                    units::state.eq("CE"),
                    units::status.eq(UnitStatus::Active),
                ))
                .returning(units::id)
                .get_result(conn)?
        }
    };
    let secondary_unit_id = {
        use schema::units;
        let existing = units::table
            .filter(units::name.eq("Unidade Seed Norte"))
            .select(units::id)
            .first::<Uuid>(conn)
            .optional()?;
        if let Some(existing_id) = existing {
            existing_id
        } else {
            diesel::insert_into(units::table)
                .values((
                    units::name.eq("Unidade Seed Norte"),
                    units::city.eq(faker_rust::address::city()),
                    units::state.eq(faker_rust::address::state_abbr()),
                    units::status.eq(UnitStatus::Active),
                ))
                .returning(units::id)
                .get_result(conn)?
        }
    };

    let staple_name = "Alimentos basicos".to_string();
    let staple_slug = slug::parameterize(&staple_name);
    let staple_category_id = {
        use schema::categories;
        let existing = categories::table
            .filter(categories::slug.eq(&staple_slug))
            .select(categories::id)
            .first::<Uuid>(conn)
            .optional()?;
        if let Some(existing_id) = existing {
            existing_id
        } else {
            diesel::insert_into(categories::table)
                .values((
                    categories::slug.eq(staple_slug),
                    categories::name.eq(staple_name),
                ))
                .returning(categories::id)
                .get_result(conn)?
        }
    };
    let cleaning_name = "Produtos de limpeza".to_string();
    let cleaning_slug = slug::parameterize(&cleaning_name);
    let cleaning_category_id = {
        use schema::categories;
        let existing = categories::table
            .filter(categories::slug.eq(&cleaning_slug))
            .select(categories::id)
            .first::<Uuid>(conn)
            .optional()?;
        if let Some(existing_id) = existing {
            existing_id
        } else {
            diesel::insert_into(categories::table)
                .values((
                    categories::slug.eq(cleaning_slug),
                    categories::name.eq(cleaning_name),
                ))
                .returning(categories::id)
                .get_result(conn)?
        }
    };
    let produce_name = "Hortifruti".to_string();
    let produce_slug = slug::parameterize(&produce_name);
    let produce_category_id = {
        use schema::categories;
        let existing = categories::table
            .filter(categories::slug.eq(&produce_slug))
            .select(categories::id)
            .first::<Uuid>(conn)
            .optional()?;
        if let Some(existing_id) = existing {
            existing_id
        } else {
            diesel::insert_into(categories::table)
                .values((
                    categories::slug.eq(produce_slug),
                    categories::name.eq(produce_name),
                ))
                .returning(categories::id)
                .get_result(conn)?
        }
    };

    let extra_category_names = [
        "Bebidas",
        "Padaria",
        "Laticinios",
        "Carnes e frios",
        "Congelados",
        "Higiene pessoal",
        "Pet shop",
        "Papelaria",
        "Mercearia",
        "Enlatados",
        "Doces e sobremesas",
        "Cereais e graos",
        "Ovos e aves",
        "Oleos e temperos",
        "Infantil",
        "Casa e utilidades",
        "Saude e bem estar",
    ];
    let mut category_ids: Vec<Uuid> = vec![
        staple_category_id,
        cleaning_category_id,
        produce_category_id,
    ];
    for category_name in extra_category_names {
        use schema::categories;
        let category_slug_value = slug::parameterize(category_name);
        let category_id = {
            let existing = categories::table
                .filter(categories::slug.eq(&category_slug_value))
                .select(categories::id)
                .first::<Uuid>(conn)
                .optional()?;
            if let Some(existing_id) = existing {
                existing_id
            } else {
                diesel::insert_into(categories::table)
                    .values((
                        categories::slug.eq(category_slug_value),
                        categories::name.eq(category_name.to_string()),
                    ))
                    .returning(categories::id)
                    .get_result(conn)?
            }
        };
        category_ids.push(category_id);
    }

    let supplier_document = "12345678000199".to_string();
    let supplier_name_value = faker_rust::company::name();
    let supplier_contact_name = format!("{} {}", name::first_name(), name::last_name());
    let supplier_id_value = {
        use schema::suppliers;
        let existing = suppliers::table
            .filter(suppliers::document.eq(&supplier_document))
            .select(suppliers::id)
            .first::<Uuid>(conn)
            .optional()?;
        if let Some(existing_id) = existing {
            existing_id
        } else {
            diesel::insert_into(suppliers::table)
                .values((
                    suppliers::name.eq(supplier_name_value),
                    suppliers::document.eq(Some(supplier_document)),
                    suppliers::contact_email.eq(Some(faker_rust::internet::email(
                        Some(&supplier_contact_name),
                        Some("example.com"),
                        None,
                    ))),
                    suppliers::contact_phone.eq(Some(faker_rust::phone_number::cell_phone())),
                    suppliers::status.eq(SupplierStatus::Active),
                ))
                .returning(suppliers::id)
                .get_result(conn)?
        }
    };
    let supplier_two_document = "22345678000199".to_string();
    let supplier_two_name_value = faker_rust::company::name();
    let supplier_two_contact_name = format!("{} {}", name::first_name(), name::last_name());
    let supplier_two_id_value = {
        use schema::suppliers;
        let existing = suppliers::table
            .filter(suppliers::document.eq(&supplier_two_document))
            .select(suppliers::id)
            .first::<Uuid>(conn)
            .optional()?;
        if let Some(existing_id) = existing {
            existing_id
        } else {
            diesel::insert_into(suppliers::table)
                .values((
                    suppliers::name.eq(supplier_two_name_value),
                    suppliers::document.eq(Some(supplier_two_document)),
                    suppliers::contact_email.eq(Some(faker_rust::internet::email(
                        Some(&supplier_two_contact_name),
                        Some("example.com"),
                        None,
                    ))),
                    suppliers::contact_phone.eq(Some(faker_rust::phone_number::cell_phone())),
                    suppliers::status.eq(SupplierStatus::Active),
                ))
                .returning(suppliers::id)
                .get_result(conn)?
        }
    };
    let supplier_three_document = "32345678000199".to_string();
    let supplier_three_name_value = format!(
        "{} {}",
        faker_rust::company::name(),
        faker_rust::company::suffix()
    );
    let supplier_three_contact_name = format!("{} {}", name::first_name(), name::last_name());
    let _supplier_three_id_value = {
        use schema::suppliers;
        let existing = suppliers::table
            .filter(suppliers::document.eq(&supplier_three_document))
            .select(suppliers::id)
            .first::<Uuid>(conn)
            .optional()?;
        if let Some(existing_id) = existing {
            existing_id
        } else {
            diesel::insert_into(suppliers::table)
                .values((
                    suppliers::name.eq(supplier_three_name_value),
                    suppliers::document.eq(Some(supplier_three_document)),
                    suppliers::contact_email.eq(Some(faker_rust::internet::email(
                        Some(&supplier_three_contact_name),
                        Some("example.com"),
                        None,
                    ))),
                    suppliers::contact_phone.eq(Some(faker_rust::phone_number::cell_phone())),
                    suppliers::status.eq(SupplierStatus::Active),
                ))
                .returning(suppliers::id)
                .get_result(conn)?
        }
    };

    if seeded_user_ids.len() > 1 {
        use schema::supplier_users;
        let link_user_id = seeded_user_ids[1];
        let exists = supplier_users::table
            .filter(
                supplier_users::user_id
                    .eq(link_user_id)
                    .and(supplier_users::supplier_id.eq(supplier_id_value)),
            )
            .select(supplier_users::user_id)
            .first::<Uuid>(conn)
            .optional()?
            .is_some();
        if !exists {
            diesel::insert_into(supplier_users::table)
                .values((
                    supplier_users::user_id.eq(link_user_id),
                    supplier_users::supplier_id.eq(supplier_id_value),
                ))
                .execute(conn)?;
        }
    }

    let rice_product_id = {
        use schema::products;
        let existing = products::table
            .filter(
                products::unit_id
                    .eq(unit_id)
                    .and(products::name.eq("Arroz 5kg")),
            )
            .select(products::id)
            .first::<Uuid>(conn)
            .optional()?;
        if let Some(existing_id) = existing {
            existing_id
        } else {
            diesel::insert_into(products::table)
                .values((
                    products::unit_id.eq(unit_id),
                    products::category_id.eq(staple_category_id),
                    products::supplier_id.eq(Some(supplier_id_value)),
                    products::name.eq("Arroz 5kg"),
                    products::unit_of_measure.eq(UnitOfMeasure::Pack),
                    products::market_price_cents.eq(3000_i64),
                    products::discount_percent.eq(20_i16),
                    products::stock_quantity.eq(50_i32),
                    products::min_stock_quantity.eq(10_i32),
                    products::status.eq(ProductStatus::Active),
                ))
                .returning(products::id)
                .get_result(conn)?
        }
    };
    let beans_product_id = {
        use schema::products;
        let existing = products::table
            .filter(
                products::unit_id
                    .eq(unit_id)
                    .and(products::name.eq("Feijao 1kg")),
            )
            .select(products::id)
            .first::<Uuid>(conn)
            .optional()?;
        if let Some(existing_id) = existing {
            existing_id
        } else {
            diesel::insert_into(products::table)
                .values((
                    products::unit_id.eq(unit_id),
                    products::category_id.eq(staple_category_id),
                    products::supplier_id.eq(Some(supplier_id_value)),
                    products::name.eq("Feijao 1kg"),
                    products::unit_of_measure.eq(UnitOfMeasure::Kg),
                    products::market_price_cents.eq(1200_i64),
                    products::discount_percent.eq(15_i16),
                    products::stock_quantity.eq(80_i32),
                    products::min_stock_quantity.eq(15_i32),
                    products::status.eq(ProductStatus::Active),
                ))
                .returning(products::id)
                .get_result(conn)?
        }
    };
    let detergent_product_id = {
        use schema::products;
        let existing = products::table
            .filter(
                products::unit_id
                    .eq(unit_id)
                    .and(products::name.eq("Detergente 500ml")),
            )
            .select(products::id)
            .first::<Uuid>(conn)
            .optional()?;
        if let Some(existing_id) = existing {
            existing_id
        } else {
            diesel::insert_into(products::table)
                .values((
                    products::unit_id.eq(unit_id),
                    products::category_id.eq(cleaning_category_id),
                    products::supplier_id.eq(Some(supplier_id_value)),
                    products::name.eq("Detergente 500ml"),
                    products::unit_of_measure.eq(UnitOfMeasure::Unit),
                    products::market_price_cents.eq(350_i64),
                    products::discount_percent.eq(20_i16),
                    products::stock_quantity.eq(100_i32),
                    products::min_stock_quantity.eq(20_i32),
                    products::status.eq(ProductStatus::Active),
                ))
                .returning(products::id)
                .get_result(conn)?
        }
    };
    let produce_product_id = {
        use schema::products;
        let existing = products::table
            .filter(
                products::unit_id
                    .eq(unit_id)
                    .and(products::name.eq("Banana prata 1kg")),
            )
            .select(products::id)
            .first::<Uuid>(conn)
            .optional()?;
        if let Some(existing_id) = existing {
            existing_id
        } else {
            diesel::insert_into(products::table)
                .values((
                    products::unit_id.eq(unit_id),
                    products::category_id.eq(produce_category_id),
                    products::supplier_id.eq(Some(supplier_two_id_value)),
                    products::name.eq("Banana prata 1kg"),
                    products::unit_of_measure.eq(UnitOfMeasure::Kg),
                    products::market_price_cents.eq(900_i64),
                    products::discount_percent.eq(25_i16),
                    products::stock_quantity.eq(60_i32),
                    products::min_stock_quantity.eq(10_i32),
                    products::status.eq(ProductStatus::Active),
                ))
                .returning(products::id)
                .get_result(conn)?
        }
    };
    let _secondary_unit_product_id = {
        use schema::products;
        let product_name_value = "Cafe torrado 500g".to_string();
        let existing = products::table
            .filter(
                products::unit_id
                    .eq(secondary_unit_id)
                    .and(products::name.eq(&product_name_value)),
            )
            .select(products::id)
            .first::<Uuid>(conn)
            .optional()?;
        if let Some(existing_id) = existing {
            existing_id
        } else {
            diesel::insert_into(products::table)
                .values((
                    products::unit_id.eq(secondary_unit_id),
                    products::category_id.eq(staple_category_id),
                    products::supplier_id.eq(Some(supplier_two_id_value)),
                    products::name.eq(product_name_value),
                    products::unit_of_measure.eq(UnitOfMeasure::Pack),
                    products::market_price_cents.eq(faker_rust::number::between(1500, 3500)),
                    products::discount_percent.eq(faker_rust::number::between(15, 30) as i16),
                    products::stock_quantity.eq(faker_rust::number::between(20, 80) as i32),
                    products::min_stock_quantity.eq(10_i32),
                    products::status.eq(ProductStatus::Active),
                ))
                .returning(products::id)
                .get_result(conn)?
        }
    };

    let product_units = [
        UnitOfMeasure::Unit,
        UnitOfMeasure::Kg,
        UnitOfMeasure::G,
        UnitOfMeasure::Literal,
        UnitOfMeasure::Milliliter,
        UnitOfMeasure::Pack,
        UnitOfMeasure::Box,
        UnitOfMeasure::Dozen,
    ];
    let supplier_ids = [
        supplier_id_value,
        supplier_two_id_value,
        _supplier_three_id_value,
    ];
    let unit_ids = [unit_id, secondary_unit_id];
    let mut all_product_ids: Vec<Uuid> = vec![
        rice_product_id,
        beans_product_id,
        detergent_product_id,
        produce_product_id,
        _secondary_unit_product_id,
    ];
    for product_index in 6..=100 {
        use schema::products;
        let category_id_value = category_ids[(product_index - 1) % category_ids.len()];
        let supplier_id_for_product = supplier_ids[(product_index - 1) % supplier_ids.len()];
        let unit_id_for_product = unit_ids[(product_index - 1) % unit_ids.len()];
        let unit_of_measure_value = product_units[(product_index - 1) % product_units.len()];
        let product_name_value = format!(
            "Produto seed {:03} - {}",
            product_index,
            faker_rust::commerce::product_name()
        );
        let existing = products::table
            .filter(
                products::unit_id
                    .eq(unit_id_for_product)
                    .and(products::name.eq(&product_name_value)),
            )
            .select(products::id)
            .first::<Uuid>(conn)
            .optional()?;
        let product_id_value = if let Some(existing_id) = existing {
            existing_id
        } else {
            diesel::insert_into(products::table)
                .values((
                    products::unit_id.eq(unit_id_for_product),
                    products::category_id.eq(category_id_value),
                    products::supplier_id.eq(Some(supplier_id_for_product)),
                    products::name.eq(product_name_value),
                    products::unit_of_measure.eq(unit_of_measure_value),
                    products::market_price_cents.eq(faker_rust::number::between(200, 15000)),
                    products::discount_percent.eq(faker_rust::number::between(15, 50) as i16),
                    products::stock_quantity.eq(faker_rust::number::between(0, 300) as i32),
                    products::min_stock_quantity.eq(faker_rust::number::between(5, 40) as i32),
                    products::status.eq(if product_index % 10 == 0 {
                        ProductStatus::Inactive
                    } else {
                        ProductStatus::Active
                    }),
                ))
                .returning(products::id)
                .get_result(conn)?
        };
        all_product_ids.push(product_id_value);
    }

    let mut member_ids: Vec<Uuid> = Vec::new();
    for (offset, seeded_user_id) in seeded_user_ids.iter().copied().take(6).enumerate() {
        if offset == 0 {
            continue;
        }
        let member_index = offset as u32;
        let member_status_value = if member_index == 5 {
            MemberStatus::Pending
        } else {
            MemberStatus::Active
        };
        let member_joined_at = if member_status_value == MemberStatus::Pending {
            None
        } else {
            Some(date!(2026 - 01 - 10))
        };
        let member_id_value = {
            use schema::members;
            let existing = members::table
                .filter(
                    members::user_id
                        .eq(seeded_user_id)
                        .and(members::unit_id.eq(unit_id)),
                )
                .select(members::id)
                .first::<Uuid>(conn)
                .optional()?;
            if let Some(existing_id) = existing {
                existing_id
            } else {
                diesel::insert_into(members::table)
                    .values((
                        members::user_id.eq(seeded_user_id),
                        members::unit_id.eq(unit_id),
                        members::membership_number.eq(format!("M-{member_index:04}")),
                        members::status.eq(member_status_value),
                        members::joined_at.eq(member_joined_at),
                    ))
                    .returning(members::id)
                    .get_result(conn)?
            }
        };
        member_ids.push(member_id_value);

        if member_status_value != MemberStatus::Pending {
            {
                use schema::capital_shares;
                let exists = capital_shares::table
                    .filter(capital_shares::member_id.eq(member_id_value))
                    .select(capital_shares::id)
                    .first::<Uuid>(conn)
                    .optional()?
                    .is_some();
                if !exists {
                    diesel::insert_into(capital_shares::table)
                        .values((
                            capital_shares::member_id.eq(member_id_value),
                            capital_shares::amount_cents.eq(10000_i64),
                            capital_shares::payment_status.eq(CapitalSharePaymentStatus::Paid),
                            capital_shares::paid_at.eq(Some(OffsetDateTime::now_utc())),
                        ))
                        .execute(conn)?;
                }
            }
            {
                use schema::credit_ledgers;
                let exists = credit_ledgers::table
                    .filter(credit_ledgers::member_id.eq(member_id_value))
                    .select(credit_ledgers::id)
                    .first::<Uuid>(conn)
                    .optional()?
                    .is_some();
                if !exists {
                    diesel::insert_into(credit_ledgers::table)
                        .values((
                            credit_ledgers::member_id.eq(member_id_value),
                            credit_ledgers::credit_limit_cents.eq(50000_i64),
                        ))
                        .execute(conn)?;
                }
            }
        }
    }

    // The canonical admin login (the first seeded user) also tests the member
    // portal. The loop above skips offset 0 because its five members own the
    // demo orders; this separate idempotent profile grants the admin account
    // portal access without joining `member_ids`, so seeded order ownership
    // and totals stay unchanged.
    {
        use schema::credit_ledgers;
        use schema::members;

        let admin_member_id = members::table
            .filter(
                members::user_id
                    .eq(admin_user_id)
                    .and(members::unit_id.eq(unit_id)),
            )
            .select(members::id)
            .first::<Uuid>(conn)
            .optional()?;

        let admin_member_id = match admin_member_id {
            Some(existing_id) => existing_id,
            None => diesel::insert_into(members::table)
                .values((
                    members::user_id.eq(admin_user_id),
                    members::unit_id.eq(unit_id),
                    members::membership_number.eq("M-0000"),
                    members::status.eq(MemberStatus::Active),
                    members::joined_at.eq(Some(date!(2026 - 01 - 10))),
                ))
                .returning(members::id)
                .get_result(conn)?,
        };

        let admin_ledger_exists = credit_ledgers::table
            .filter(credit_ledgers::member_id.eq(admin_member_id))
            .select(credit_ledgers::id)
            .first::<Uuid>(conn)
            .optional()?
            .is_some();
        if !admin_ledger_exists {
            diesel::insert_into(credit_ledgers::table)
                .values((
                    credit_ledgers::member_id.eq(admin_member_id),
                    credit_ledgers::credit_limit_cents.eq(50000_i64),
                ))
                .execute(conn)?;
        }
    }

    let first_member_id = member_ids
        .first()
        .copied()
        .ok_or("seed requires at least one member")?;

    let purchase_request_id_value = {
        use schema::purchase_requests;
        let existing = purchase_requests::table
            .filter(purchase_requests::created_by.eq(admin_user_id))
            .select(purchase_requests::id)
            .first::<Uuid>(conn)
            .optional()?;
        if let Some(existing_id) = existing {
            existing_id
        } else {
            diesel::insert_into(purchase_requests::table)
                .values((
                    purchase_requests::created_by.eq(admin_user_id),
                    purchase_requests::status.eq(PurchaseRequestStatus::Quoting),
                ))
                .returning(purchase_requests::id)
                .get_result(conn)?
        }
    };
    let purchase_request_item_id_value = {
        use schema::purchase_request_items;
        let existing = purchase_request_items::table
            .filter(
                purchase_request_items::purchase_request_id
                    .eq(purchase_request_id_value)
                    .and(purchase_request_items::product_id.eq(rice_product_id)),
            )
            .select(purchase_request_items::id)
            .first::<Uuid>(conn)
            .optional()?;
        if let Some(existing_id) = existing {
            existing_id
        } else {
            diesel::insert_into(purchase_request_items::table)
                .values((
                    purchase_request_items::purchase_request_id.eq(purchase_request_id_value),
                    purchase_request_items::product_id.eq(rice_product_id),
                    purchase_request_items::quantity.eq(20_i32),
                ))
                .returning(purchase_request_items::id)
                .get_result(conn)?
        }
    };
    let quote_id_value = {
        use schema::supplier_quotes;
        let existing = supplier_quotes::table
            .filter(
                supplier_quotes::purchase_request_id
                    .eq(purchase_request_id_value)
                    .and(supplier_quotes::supplier_id.eq(supplier_id_value)),
            )
            .select(supplier_quotes::id)
            .first::<Uuid>(conn)
            .optional()?;
        if let Some(existing_id) = existing {
            existing_id
        } else {
            diesel::insert_into(supplier_quotes::table)
                .values((
                    supplier_quotes::purchase_request_id.eq(purchase_request_id_value),
                    supplier_quotes::supplier_id.eq(supplier_id_value),
                    supplier_quotes::status.eq(SupplierQuoteStatus::Received),
                    supplier_quotes::valid_until.eq(Some(date!(2026 - 12 - 31))),
                ))
                .returning(supplier_quotes::id)
                .get_result(conn)?
        }
    };
    {
        use schema::supplier_quote_items;
        let exists = supplier_quote_items::table
            .filter(supplier_quote_items::quote_id.eq(quote_id_value).and(
                supplier_quote_items::purchase_request_item_id.eq(purchase_request_item_id_value),
            ))
            .select(supplier_quote_items::id)
            .first::<Uuid>(conn)
            .optional()?
            .is_some();
        if !exists {
            diesel::insert_into(supplier_quote_items::table)
                .values((
                    supplier_quote_items::quote_id.eq(quote_id_value),
                    supplier_quote_items::purchase_request_item_id
                        .eq(purchase_request_item_id_value),
                    supplier_quote_items::unit_price_cents.eq(2400_i64),
                ))
                .execute(conn)?;
        }
    }

    {
        use schema::stock_movements;
        let exists =
            stock_movements::table
                .filter(stock_movements::product_id.eq(rice_product_id).and(
                    stock_movements::reference_note.eq(Some("seed:initial-receipt".to_string())),
                ))
                .select(stock_movements::id)
                .first::<Uuid>(conn)
                .optional()?
                .is_some();
        if !exists {
            diesel::insert_into(stock_movements::table)
                .values((
                    stock_movements::product_id.eq(rice_product_id),
                    stock_movements::movement_type.eq(StockMovementType::PurchaseReceipt),
                    stock_movements::quantity.eq(20_i32),
                    stock_movements::order_id.eq(None::<Uuid>),
                    stock_movements::purchase_request_id.eq(Some(purchase_request_id_value)),
                    stock_movements::reference_note.eq(Some("seed:initial-receipt".to_string())),
                    stock_movements::created_by.eq(admin_user_id),
                ))
                .execute(conn)?;
        }
    }

    let order_id_value = {
        use schema::orders;
        let existing = orders::table
            .filter(
                orders::member_id
                    .eq(first_member_id)
                    .and(orders::unit_id.eq(unit_id)),
            )
            .select(orders::id)
            .first::<Uuid>(conn)
            .optional()?;
        if let Some(existing_id) = existing {
            existing_id
        } else {
            diesel::insert_into(orders::table)
                .values((
                    orders::member_id.eq(first_member_id),
                    orders::unit_id.eq(unit_id),
                    orders::status.eq(OrderStatus::Confirmed),
                    orders::payment_method.eq(OrderPaymentMethod::Upfront),
                    orders::pickup_code
                        .eq(backend::services::order_service::generate_pickup_code()),
                ))
                .returning(orders::id)
                .get_result(conn)?
        }
    };
    {
        use schema::order_items;
        let exists = order_items::table
            .filter(
                order_items::order_id
                    .eq(order_id_value)
                    .and(order_items::product_id.eq(rice_product_id)),
            )
            .select(order_items::id)
            .first::<Uuid>(conn)
            .optional()?
            .is_some();
        if !exists {
            diesel::insert_into(order_items::table)
                .values((
                    order_items::order_id.eq(order_id_value),
                    order_items::product_id.eq(rice_product_id),
                    order_items::quantity.eq(2_i32),
                    order_items::unit_price_cents.eq(2400_i64),
                ))
                .execute(conn)?;
        }
        let exists_beans = order_items::table
            .filter(
                order_items::order_id
                    .eq(order_id_value)
                    .and(order_items::product_id.eq(beans_product_id)),
            )
            .select(order_items::id)
            .first::<Uuid>(conn)
            .optional()?
            .is_some();
        if !exists_beans {
            diesel::insert_into(order_items::table)
                .values((
                    order_items::order_id.eq(order_id_value),
                    order_items::product_id.eq(beans_product_id),
                    order_items::quantity.eq(1_i32),
                    order_items::unit_price_cents.eq(1020_i64),
                ))
                .execute(conn)?;
        }
    }
    {
        use schema::orders;
        diesel::update(orders::table.filter(orders::id.eq(order_id_value)))
            .set(orders::total_amount_cents.eq(5820_i64))
            .execute(conn)?;
    }

    let payment_id_value = {
        use schema::payments;
        let existing = payments::table
            .filter(
                payments::order_id
                    .eq(order_id_value)
                    .and(payments::purpose.eq(PaymentPurpose::Order)),
            )
            .select(payments::id)
            .first::<Uuid>(conn)
            .optional()?;
        if let Some(existing_id) = existing {
            existing_id
        } else {
            diesel::insert_into(payments::table)
                .values((
                    payments::member_id.eq(first_member_id),
                    payments::purpose.eq(PaymentPurpose::Order),
                    payments::order_id.eq(Some(order_id_value)),
                    payments::capital_share_id.eq(None::<Uuid>),
                    payments::amount_cents.eq(5820_i64),
                    payments::method.eq(PaymentMethod::Pix),
                    payments::status.eq(PaymentStatus::Confirmed),
                    payments::gateway_reference.eq(Some(format!(
                        "seed-gw-{}",
                        faker_rust::commerce::promotion_code()
                    ))),
                    payments::paid_at.eq(Some(OffsetDateTime::now_utc())),
                ))
                .returning(payments::id)
                .get_result(conn)?
        }
    };

    {
        use schema::financial_entries;
        let debit_exists = financial_entries::table
            .filter(
                financial_entries::order_id
                    .eq(order_id_value)
                    .and(financial_entries::entry_type.eq(FinancialEntryType::PurchaseDebit)),
            )
            .select(financial_entries::id)
            .first::<Uuid>(conn)
            .optional()?
            .is_some();
        if !debit_exists {
            diesel::insert_into(financial_entries::table)
                .values((
                    financial_entries::member_id.eq(first_member_id),
                    financial_entries::order_id.eq(Some(order_id_value)),
                    financial_entries::payment_id.eq(None::<Uuid>),
                    financial_entries::surplus_id.eq(None::<Uuid>),
                    financial_entries::reverses_entry_id.eq(None::<Uuid>),
                    financial_entries::entry_type.eq(FinancialEntryType::PurchaseDebit),
                    financial_entries::amount_cents.eq(5820_i64),
                    financial_entries::reference_note.eq(Some(format!(
                        "seed:order-debit:{}",
                        faker_rust::lorem::words(2)
                    ))),
                    financial_entries::created_by.eq(admin_user_id),
                ))
                .execute(conn)?;
        }
        let credit_exists = financial_entries::table
            .filter(
                financial_entries::payment_id
                    .eq(payment_id_value)
                    .and(financial_entries::entry_type.eq(FinancialEntryType::PaymentCredit)),
            )
            .select(financial_entries::id)
            .first::<Uuid>(conn)
            .optional()?
            .is_some();
        if !credit_exists {
            diesel::insert_into(financial_entries::table)
                .values((
                    financial_entries::member_id.eq(first_member_id),
                    financial_entries::order_id.eq(None::<Uuid>),
                    financial_entries::payment_id.eq(Some(payment_id_value)),
                    financial_entries::surplus_id.eq(None::<Uuid>),
                    financial_entries::reverses_entry_id.eq(None::<Uuid>),
                    financial_entries::entry_type.eq(FinancialEntryType::PaymentCredit),
                    financial_entries::amount_cents.eq(5820_i64),
                    financial_entries::reference_note.eq(Some("seed:payment-credit".to_string())),
                    financial_entries::created_by.eq(admin_user_id),
                ))
                .execute(conn)?;
        }
    }

    let surplus_id_value = {
        use schema::surpluses;
        let existing = surpluses::table
            .filter(
                surpluses::unit_id
                    .eq(unit_id)
                    .and(surpluses::period_start.eq(date!(2026 - 01 - 01))),
            )
            .select(surpluses::id)
            .first::<Uuid>(conn)
            .optional()?;
        if let Some(existing_id) = existing {
            existing_id
        } else {
            diesel::insert_into(surpluses::table)
                .values((
                    surpluses::unit_id.eq(unit_id),
                    surpluses::period_start.eq(date!(2026 - 01 - 01)),
                    surpluses::period_end.eq(date!(2026 - 06 - 30)),
                    surpluses::total_amount_cents.eq(10000_i64),
                    surpluses::distribution_criteria.eq(DistributionCriteria::TransactionVolume),
                    surpluses::status.eq(SurplusStatus::Calculated),
                    surpluses::assembly_minutes_reference.eq(Some(format!(
                        "ATA-SEED-{}-{}",
                        faker_rust::number::between(2024, 2026),
                        faker_rust::number::number()
                    ))),
                    surpluses::approved_by.eq(None::<Uuid>),
                    surpluses::approved_at.eq(None::<OffsetDateTime>),
                ))
                .returning(surpluses::id)
                .get_result(conn)?
        }
    };
    {
        use schema::surplus_distributions;
        let exists = surplus_distributions::table
            .filter(
                surplus_distributions::surplus_id
                    .eq(surplus_id_value)
                    .and(surplus_distributions::member_id.eq(first_member_id)),
            )
            .select(surplus_distributions::id)
            .first::<Uuid>(conn)
            .optional()?
            .is_some();
        if !exists {
            diesel::insert_into(surplus_distributions::table)
                .values((
                    surplus_distributions::surplus_id.eq(surplus_id_value),
                    surplus_distributions::member_id.eq(first_member_id),
                    surplus_distributions::amount_cents.eq(2500_i64),
                    surplus_distributions::paid_at.eq(None::<OffsetDateTime>),
                ))
                .execute(conn)?;
        }
    }

    let kyc_verification_id_value = {
        use schema::kyc_verifications;
        let existing = kyc_verifications::table
            .filter(kyc_verifications::member_id.eq(first_member_id))
            .select(kyc_verifications::id)
            .first::<Uuid>(conn)
            .optional()?;
        if let Some(existing_id) = existing {
            existing_id
        } else {
            diesel::insert_into(kyc_verifications::table)
                .values((
                    kyc_verifications::member_id.eq(first_member_id),
                    kyc_verifications::status.eq(KycStatus::Pending),
                    kyc_verifications::reviewed_by.eq(None::<Uuid>),
                    kyc_verifications::reviewed_at.eq(None::<OffsetDateTime>),
                    kyc_verifications::rejection_reason.eq(None::<String>),
                ))
                .returning(kyc_verifications::id)
                .get_result(conn)?
        }
    };
    {
        use schema::kyc_documents;
        let exists = kyc_documents::table
            .filter(
                kyc_documents::verification_id
                    .eq(kyc_verification_id_value)
                    .and(kyc_documents::document_type.eq(KycDocumentType::NationalId)),
            )
            .select(kyc_documents::id)
            .first::<Uuid>(conn)
            .optional()?
            .is_some();
        if !exists {
            diesel::insert_into(kyc_documents::table)
                .values((
                    kyc_documents::verification_id.eq(kyc_verification_id_value),
                    kyc_documents::document_type.eq(KycDocumentType::NationalId),
                    kyc_documents::storage_key.eq("seed/kyc/national-id-sample.jpg".to_string()),
                ))
                .execute(conn)?;
        }
    }

    {
        use schema::notifications;
        let exists = notifications::table
            .filter(
                notifications::user_id
                    .eq(admin_user_id)
                    .and(notifications::title.eq("Seed notification".to_string())),
            )
            .select(notifications::id)
            .first::<Uuid>(conn)
            .optional()?
            .is_some();
        if !exists {
            diesel::insert_into(notifications::table)
                .values((
                    notifications::user_id.eq(admin_user_id),
                    notifications::channel.eq(NotificationChannel::Push),
                    notifications::kind.eq(NotificationKind::MembershipStatus),
                    notifications::status.eq(NotificationStatus::Sent),
                    notifications::title.eq("Seed notification".to_string()),
                    notifications::body.eq(faker_rust::lorem::sentence(None)),
                    notifications::sent_at.eq(Some(OffsetDateTime::now_utc())),
                    notifications::read_at.eq(None::<OffsetDateTime>),
                ))
                .execute(conn)?;
        }
    }
    {
        use schema::push_devices;
        let exists = push_devices::table
            .filter(
                push_devices::user_id
                    .eq(admin_user_id)
                    .and(push_devices::push_token.eq("seed-push-token-admin".to_string())),
            )
            .select(push_devices::id)
            .first::<Uuid>(conn)
            .optional()?
            .is_some();
        if !exists {
            diesel::insert_into(push_devices::table)
                .values((
                    push_devices::user_id.eq(admin_user_id),
                    push_devices::platform.eq(PushPlatform::Android),
                    push_devices::push_token.eq("seed-push-token-admin".to_string()),
                    push_devices::last_seen_at.eq(Some(OffsetDateTime::now_utc())),
                ))
                .execute(conn)?;
        }
    }
    {
        use schema::oauth_identities;
        let exists = oauth_identities::table
            .filter(
                oauth_identities::provider
                    .eq(OAuthProvider::Google)
                    .and(oauth_identities::provider_user_id.eq("seed-google-admin".to_string())),
            )
            .select(oauth_identities::id)
            .first::<Uuid>(conn)
            .optional()?
            .is_some();
        if !exists {
            diesel::insert_into(oauth_identities::table)
                .values((
                    oauth_identities::user_id.eq(admin_user_id),
                    oauth_identities::provider.eq(OAuthProvider::Google),
                    oauth_identities::provider_user_id.eq("seed-google-admin".to_string()),
                ))
                .execute(conn)?;
        }
    }

    let _ = detergent_product_id;
    let _ = produce_product_id;

    for member_index in 0..member_ids.len() {
        let member_id_value = member_ids[member_index];
        let product_id_for_order = all_product_ids[(member_index + 10) % all_product_ids.len()];
        let order_seed_note = format!("seed:order-extra-{member_index}");
        let order_id_extra = {
            use schema::orders;
            let existing = orders::table
                .filter(
                    orders::member_id
                        .eq(member_id_value)
                        .and(orders::payment_method.eq(OrderPaymentMethod::MutualCredit)),
                )
                .select(orders::id)
                .first::<Uuid>(conn)
                .optional()?;
            if let Some(existing_id) = existing {
                existing_id
            } else {
                diesel::insert_into(orders::table)
                    .values((
                        orders::member_id.eq(member_id_value),
                        orders::unit_id.eq(unit_id),
                        orders::status.eq(OrderStatus::Open),
                        orders::payment_method.eq(OrderPaymentMethod::MutualCredit),
                        orders::pickup_code
                            .eq(backend::services::order_service::generate_pickup_code()),
                    ))
                    .returning(orders::id)
                    .get_result(conn)?
            }
        };
        {
            use schema::order_items;
            let quantity_value = (member_index as i32 + 1) * 2;
            let unit_price_value = 500_i64 + (member_index as i64 * 100);
            let exists = order_items::table
                .filter(
                    order_items::order_id
                        .eq(order_id_extra)
                        .and(order_items::product_id.eq(product_id_for_order)),
                )
                .select(order_items::id)
                .first::<Uuid>(conn)
                .optional()?
                .is_some();
            if !exists {
                diesel::insert_into(order_items::table)
                    .values((
                        order_items::order_id.eq(order_id_extra),
                        order_items::product_id.eq(product_id_for_order),
                        order_items::quantity.eq(quantity_value),
                        order_items::unit_price_cents.eq(unit_price_value),
                    ))
                    .execute(conn)?;
            }
            let total_value = quantity_value as i64 * unit_price_value;
            use schema::orders;
            diesel::update(orders::table.filter(orders::id.eq(order_id_extra)))
                .set(orders::total_amount_cents.eq(total_value))
                .execute(conn)?;

            {
                use schema::stock_movements;
                let exists_movement = stock_movements::table
                    .filter(
                        stock_movements::order_id
                            .eq(order_id_extra)
                            .and(stock_movements::reference_note.eq(Some(order_seed_note.clone()))),
                    )
                    .select(stock_movements::id)
                    .first::<Uuid>(conn)
                    .optional()?
                    .is_some();
                if !exists_movement {
                    diesel::insert_into(stock_movements::table)
                        .values((
                            stock_movements::product_id.eq(product_id_for_order),
                            stock_movements::movement_type.eq(StockMovementType::OrderReserved),
                            stock_movements::quantity.eq(quantity_value),
                            stock_movements::order_id.eq(Some(order_id_extra)),
                            stock_movements::purchase_request_id.eq(None::<Uuid>),
                            stock_movements::reference_note.eq(Some(order_seed_note)),
                            stock_movements::created_by.eq(admin_user_id),
                        ))
                        .execute(conn)?;
                }
            }
        }
    }

    for (notification_index, seeded_user_id) in seeded_user_ids.iter().copied().take(10).enumerate()
    {
        use schema::notifications;
        let title_value = format!("Seed notification {}", notification_index + 1);
        let exists = notifications::table
            .filter(
                notifications::user_id
                    .eq(seeded_user_id)
                    .and(notifications::title.eq(title_value.clone())),
            )
            .select(notifications::id)
            .first::<Uuid>(conn)
            .optional()?
            .is_some();
        if !exists {
            diesel::insert_into(notifications::table)
                .values((
                    notifications::user_id.eq(seeded_user_id),
                    notifications::channel.eq(NotificationChannel::Email),
                    notifications::kind.eq(NotificationKind::OrderStatus),
                    notifications::status.eq(NotificationStatus::Pending),
                    notifications::title.eq(title_value),
                    notifications::body.eq(faker_rust::lorem::sentence(None)),
                    notifications::sent_at.eq(None::<OffsetDateTime>),
                    notifications::read_at.eq(None::<OffsetDateTime>),
                ))
                .execute(conn)?;
        }
    }

    println!(
        "Domain seed completed (unit/categories/suppliers/products/members/orders/payments/kyc/etc.)"
    );
    Ok(())
}
fn main() -> SeedResult<()> {
    dotenvy::dotenv().ok();

    // The guard runs before any other environment variable is read: loading
    // the whole AppConfig first would demand every production secret from a
    // run that is about to be refused anyway.
    let configured_password = env::var(SEED_PASSWORD_ENV_VAR)
        .map(|value| value.trim().to_string())
        .ok()
        .filter(|value| !value.is_empty());
    let seed_password = resolve_seed_admin_password(
        configured_password.as_deref(),
        seed_environment_is_production_like(),
    )?;
    let password_notice = format!("configured via {SEED_PASSWORD_ENV_VAR}");

    // Check if user wants to send test emails (exit early)
    if env::args().any(|arg| arg == "--send-test-emails") {
        // A runtime that fails to build is an error of the seed, not a panic.
        return tokio::runtime::Runtime::new()
            .map_err(|error| format!("failed to build the tokio runtime: {error}"))?
            .block_on(send_test_emails());
    }

    let pool = pool()?;
    let mut conn = pool.get()?;
    let security = build_security_service()?;

    // Configure faker-rust for reproducible, locale-appropriate seed data.
    FakerConfig::set_locale("pt-BR");
    FakerConfig::set_seed(20_261_229);

    let mut seeded_user_ids: Vec<Uuid> = Vec::with_capacity(100);
    conn.transaction(|conn| {
        // Canonical RBAC catalog: roles, permissions, and allow links. The
        // seed reuses it and never invents a role of its own, so the catalog
        // the admin screens edit is the one the subjects carry.
        let canonical_roles = rbac_catalog_service::ensure_canonical_catalog(conn)?;

        for index in 1..=100 {
            let user_data = generate_user_data(index);
            let user_id = ensure_user(conn, &security, index, &seed_password)?;
            let _profile_id = ensure_profile(conn, user_id, index, &user_data)?;
            let role_id = canonical_roles[role_for(index)];
            ensure_user_roles(conn, user_id, &[role_id])?;
            let _audit_log_id = ensure_audit_log(conn, user_id, index)?;
            seeded_user_ids.push(user_id);
        }

        seed_domain(conn, &seeded_user_ids)?;
        Ok::<(), Box<dyn std::error::Error + Send + Sync>>(())
    })?;

    println!("Seed completed successfully");
    println!("Admin email: admin@example.com");
    println!("Seed password: {password_notice}");
    print_seed_subjects(&mut conn, &security, &password_notice)?;
    print_counts(&mut conn)?;

    Ok(())
}
