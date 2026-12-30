use diesel::{Insertable, Queryable, Selectable};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::db::schema::notifications;

crate::smallint_enum! {
    pub enum NotificationChannel {
        Email = 1 => "email",
        Sms = 2 => "sms",
        WhatsApp = 3 => "whatsapp",
        Push = 4 => "push",
    }
}

crate::smallint_enum! {
    pub enum NotificationKind {
        CreditLimitWarning = 1 => "credit_limit_warning",
        LowStock = 2 => "low_stock",
        OrderStatus = 3 => "order_status",
        SurplusDistributed = 4 => "surplus_distributed",
        MembershipStatus = 5 => "membership_status",
    }
}

crate::smallint_enum! {
    pub enum NotificationStatus {
        Pending = 1 => "pending",
        Sent = 2 => "sent",
        Failed = 3 => "failed",
        Read = 4 => "read",
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, Queryable, Selectable, ToSchema)]
#[diesel(table_name = notifications)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct Notification {
    #[serde(default)]
    pub id: Uuid,
    pub user_id: Uuid,
    pub channel: NotificationChannel,
    pub kind: NotificationKind,
    pub status: NotificationStatus,
    pub title: String,
    pub body: String,
    #[serde(with = "crate::utils::wire_time::option")]
    pub sent_at: Option<OffsetDateTime>,
    #[serde(with = "crate::utils::wire_time::option")]
    pub read_at: Option<OffsetDateTime>,
    #[serde(with = "crate::utils::wire_time::datetime")]
    pub created_at: OffsetDateTime,
}

#[derive(Serialize, Deserialize, Debug, Clone, Insertable, ToSchema)]
#[diesel(table_name = notifications)]
pub struct NewNotification {
    pub user_id: Uuid,
    pub channel: NotificationChannel,
    pub kind: NotificationKind,
    #[serde(default)]
    pub status: NotificationStatus,
    pub title: String,
    pub body: String,
    #[serde(with = "crate::utils::wire_time::option")]
    pub sent_at: Option<OffsetDateTime>,
    #[serde(with = "crate::utils::wire_time::option")]
    pub read_at: Option<OffsetDateTime>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_every_column_of_notifications() {
        use diesel::prelude::*;
        let _select =
            notifications::table.select(<Notification as diesel::prelude::SelectableHelper<
                diesel::pg::Pg,
            >>::as_select());
    }

    #[test]
    fn notification_enums_match_the_migration() {
        assert_eq!(NotificationChannel::WhatsApp.as_i16(), 3);
        assert_eq!(NotificationKind::SurplusDistributed.as_i16(), 4);
        assert_eq!(NotificationStatus::Read.as_i16(), 4);
    }
}
