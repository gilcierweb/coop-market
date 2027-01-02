// @generated automatically by Diesel CLI.

diesel::table! {
    api_keys (id) {
        id -> Uuid,
        #[max_length = 255]
        label -> Varchar,
        #[max_length = 64]
        key_digest -> Bpchar,
        scope -> Int2,
        expires_at -> Nullable<Timestamptz>,
        revoked_at -> Nullable<Timestamptz>,
        last_used_at -> Nullable<Timestamptz>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    audit_logs (id) {
        id -> Uuid,
        actor_user_id -> Nullable<Uuid>,
        #[max_length = 255]
        actor_role_snapshot -> Nullable<Varchar>,
        #[max_length = 255]
        action -> Varchar,
        #[max_length = 255]
        resource_type -> Varchar,
        resource_id -> Nullable<Uuid>,
        ip_address -> Nullable<Inet>,
        #[max_length = 500]
        user_agent -> Nullable<Varchar>,
        request_id -> Nullable<Uuid>,
        changes -> Jsonb,
        metadata -> Jsonb,
        created_at -> Timestamptz,
        #[max_length = 64]
        prev_hash -> Nullable<Varchar>,
        #[max_length = 64]
        hash -> Varchar,
        #[max_length = 64]
        anchor_hmac -> Nullable<Varchar>,
    }
}

diesel::table! {
    capital_shares (id) {
        id -> Uuid,
        member_id -> Uuid,
        amount_cents -> Int8,
        payment_status -> Int2,
        paid_at -> Nullable<Timestamptz>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    categories (id) {
        id -> Uuid,
        #[max_length = 100]
        slug -> Varchar,
        #[max_length = 255]
        name -> Varchar,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    credit_ledgers (id) {
        id -> Uuid,
        member_id -> Uuid,
        credit_limit_cents -> Int8,
        balance_cents -> Int8,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    financial_entries (id) {
        id -> Uuid,
        member_id -> Uuid,
        order_id -> Nullable<Uuid>,
        payment_id -> Nullable<Uuid>,
        surplus_id -> Nullable<Uuid>,
        reverses_entry_id -> Nullable<Uuid>,
        entry_type -> Int2,
        amount_cents -> Int8,
        reference_note -> Nullable<Text>,
        created_by -> Uuid,
        created_at -> Timestamptz,
    }
}

diesel::table! {
    kyc_documents (id) {
        id -> Uuid,
        verification_id -> Uuid,
        document_type -> Int2,
        storage_key -> Text,
        created_at -> Timestamptz,
    }
}

diesel::table! {
    kyc_verifications (id) {
        id -> Uuid,
        member_id -> Uuid,
        status -> Int2,
        reviewed_by -> Nullable<Uuid>,
        reviewed_at -> Nullable<Timestamptz>,
        rejection_reason -> Nullable<Text>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    magic_link_tokens (id) {
        id -> Uuid,
        user_id -> Uuid,
        #[max_length = 255]
        token_digest -> Varchar,
        request_ip -> Nullable<Inet>,
        user_agent -> Nullable<Text>,
        expires_at -> Timestamptz,
        consumed_at -> Nullable<Timestamptz>,
        created_at -> Timestamptz,
    }
}

diesel::table! {
    members (id) {
        id -> Uuid,
        user_id -> Uuid,
        unit_id -> Uuid,
        #[max_length = 50]
        membership_number -> Varchar,
        status -> Int2,
        joined_at -> Nullable<Date>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    membership_requests (id) {
        id -> Uuid,
        user_id -> Uuid,
        unit_id -> Uuid,
        #[max_length = 120]
        full_name -> Varchar,
        #[max_length = 30]
        phone -> Nullable<Varchar>,
        message -> Nullable<Text>,
        status -> Int2,
        reviewed_by -> Nullable<Uuid>,
        reviewed_at -> Nullable<Timestamptz>,
        #[max_length = 255]
        rejection_reason -> Nullable<Varchar>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    notifications (id) {
        id -> Uuid,
        user_id -> Uuid,
        channel -> Int2,
        kind -> Int2,
        status -> Int2,
        #[max_length = 255]
        title -> Varchar,
        body -> Text,
        sent_at -> Nullable<Timestamptz>,
        read_at -> Nullable<Timestamptz>,
        created_at -> Timestamptz,
    }
}

diesel::table! {
    oauth_identities (id) {
        id -> Uuid,
        user_id -> Uuid,
        provider -> Int2,
        #[max_length = 255]
        provider_user_id -> Varchar,
        created_at -> Timestamptz,
    }
}

diesel::table! {
    order_items (id) {
        id -> Uuid,
        order_id -> Uuid,
        product_id -> Uuid,
        quantity -> Int4,
        unit_price_cents -> Int8,
        created_at -> Timestamptz,
    }
}

diesel::table! {
    orders (id) {
        id -> Uuid,
        member_id -> Uuid,
        unit_id -> Uuid,
        status -> Int2,
        payment_method -> Int2,
        total_amount_cents -> Int8,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
        #[max_length = 12]
        pickup_code -> Varchar,
    }
}

diesel::table! {
    payments (id) {
        id -> Uuid,
        member_id -> Uuid,
        purpose -> Int2,
        order_id -> Nullable<Uuid>,
        capital_share_id -> Nullable<Uuid>,
        amount_cents -> Int8,
        method -> Int2,
        status -> Int2,
        #[max_length = 255]
        gateway_reference -> Nullable<Varchar>,
        paid_at -> Nullable<Timestamptz>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    permissions (id) {
        id -> Uuid,
        #[max_length = 255]
        code -> Varchar,
        #[max_length = 255]
        name -> Varchar,
        description -> Nullable<Text>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    products (id) {
        id -> Uuid,
        unit_id -> Uuid,
        category_id -> Uuid,
        supplier_id -> Nullable<Uuid>,
        #[max_length = 255]
        name -> Varchar,
        description -> Nullable<Text>,
        unit_of_measure -> Int2,
        market_price_cents -> Int8,
        cost_price_cents -> Nullable<Int8>,
        discount_percent -> Int2,
        #[max_length = 14]
        barcode -> Nullable<Varchar>,
        #[max_length = 255]
        brand -> Nullable<Varchar>,
        expires_on -> Nullable<Date>,
        stock_quantity -> Int4,
        min_stock_quantity -> Int4,
        status -> Int2,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    profiles (id) {
        id -> Uuid,
        user_id -> Uuid,
        #[max_length = 255]
        first_name -> Nullable<Varchar>,
        #[max_length = 255]
        last_name -> Nullable<Varchar>,
        #[max_length = 255]
        full_name -> Nullable<Varchar>,
        #[max_length = 255]
        nickname -> Nullable<Varchar>,
        #[max_length = 255]
        slug -> Nullable<Varchar>,
        bio -> Nullable<Text>,
        #[max_length = 500]
        avatar -> Nullable<Varchar>,
        birthday -> Nullable<Date>,
        cpf_encrypted -> Nullable<Bytea>,
        cpf_blind_index -> Nullable<Bytea>,
        phone_encrypted -> Nullable<Bytea>,
        phone_blind_index -> Nullable<Bytea>,
        whatsapp_encrypted -> Nullable<Bytea>,
        whatsapp_blind_index -> Nullable<Bytea>,
        status -> Bool,
        social_network -> Jsonb,
        encryption_key_version -> Int4,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    purchase_request_items (id) {
        id -> Uuid,
        purchase_request_id -> Uuid,
        product_id -> Uuid,
        quantity -> Int4,
    }
}

diesel::table! {
    purchase_requests (id) {
        id -> Uuid,
        created_by -> Uuid,
        status -> Int2,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    push_devices (id) {
        id -> Uuid,
        user_id -> Uuid,
        platform -> Int2,
        push_token -> Text,
        last_seen_at -> Nullable<Timestamptz>,
        created_at -> Timestamptz,
    }
}

diesel::table! {
    refresh_tokens (id) {
        id -> Uuid,
        user_id -> Uuid,
        #[max_length = 255]
        token_hash -> Varchar,
        device_info -> Nullable<Text>,
        #[max_length = 45]
        ip_address -> Nullable<Varchar>,
        expires_at -> Timestamptz,
        revoked_at -> Nullable<Timestamptz>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    roles (id) {
        id -> Uuid,
        #[max_length = 50]
        name -> Varchar,
        #[max_length = 255]
        resource_type -> Nullable<Varchar>,
        resource_id -> Nullable<Uuid>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    roles_permissions (role_id, permission_id) {
        role_id -> Uuid,
        permission_id -> Uuid,
        effect -> Int2,
        created_at -> Timestamptz,
    }
}

diesel::table! {
    stock_movements (id) {
        id -> Uuid,
        product_id -> Uuid,
        movement_type -> Int2,
        quantity -> Int4,
        order_id -> Nullable<Uuid>,
        purchase_request_id -> Nullable<Uuid>,
        reference_note -> Nullable<Text>,
        created_by -> Uuid,
        created_at -> Timestamptz,
    }
}

diesel::table! {
    supplier_quote_items (id) {
        id -> Uuid,
        quote_id -> Uuid,
        purchase_request_item_id -> Uuid,
        unit_price_cents -> Int8,
    }
}

diesel::table! {
    supplier_quotes (id) {
        id -> Uuid,
        purchase_request_id -> Uuid,
        supplier_id -> Uuid,
        status -> Int2,
        valid_until -> Nullable<Date>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    supplier_users (user_id) {
        user_id -> Uuid,
        supplier_id -> Uuid,
        created_at -> Timestamptz,
    }
}

diesel::table! {
    suppliers (id) {
        id -> Uuid,
        #[max_length = 255]
        name -> Varchar,
        #[max_length = 20]
        document -> Nullable<Varchar>,
        #[max_length = 255]
        contact_email -> Nullable<Varchar>,
        #[max_length = 50]
        contact_phone -> Nullable<Varchar>,
        status -> Int2,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    surplus_distributions (id) {
        id -> Uuid,
        surplus_id -> Uuid,
        member_id -> Uuid,
        amount_cents -> Int8,
        paid_at -> Nullable<Timestamptz>,
        created_at -> Timestamptz,
    }
}

diesel::table! {
    surpluses (id) {
        id -> Uuid,
        unit_id -> Uuid,
        period_start -> Date,
        period_end -> Date,
        total_amount_cents -> Int8,
        distribution_criteria -> Int2,
        status -> Int2,
        assembly_minutes_reference -> Nullable<Text>,
        approved_by -> Nullable<Uuid>,
        approved_at -> Nullable<Timestamptz>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    units (id) {
        id -> Uuid,
        #[max_length = 255]
        name -> Varchar,
        #[max_length = 255]
        city -> Varchar,
        #[max_length = 2]
        state -> Bpchar,
        status -> Int2,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    users (id) {
        id -> Uuid,
        email_blind_index -> Bytea,
        email_encrypted -> Bytea,
        #[max_length = 255]
        encrypted_password -> Varchar,
        #[max_length = 255]
        reset_password_token_digest -> Nullable<Varchar>,
        reset_password_sent_at -> Nullable<Timestamptz>,
        remember_created_at -> Nullable<Timestamptz>,
        sign_in_count -> Int4,
        current_sign_in_at -> Nullable<Timestamptz>,
        last_sign_in_at -> Nullable<Timestamptz>,
        current_sign_in_ip -> Nullable<Inet>,
        last_sign_in_ip -> Nullable<Inet>,
        #[max_length = 255]
        confirmation_token_digest -> Nullable<Varchar>,
        confirmed_at -> Nullable<Timestamptz>,
        confirmation_sent_at -> Nullable<Timestamptz>,
        unconfirmed_email_blind_index -> Nullable<Bytea>,
        unconfirmed_email_encrypted -> Nullable<Bytea>,
        failed_attempts -> Int4,
        #[max_length = 255]
        unlock_token_digest -> Nullable<Varchar>,
        locked_at -> Nullable<Timestamptz>,
        #[max_length = 255]
        otp_secret -> Nullable<Varchar>,
        otp_enabled_at -> Nullable<Timestamptz>,
        otp_backup_codes -> Nullable<Array<Nullable<Text>>>,
        otp_key_version -> Int4,
        encryption_key_version -> Int4,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    users_roles (user_id, role_id) {
        user_id -> Uuid,
        role_id -> Uuid,
    }
}

diesel::joinable!(audit_logs -> users (actor_user_id));
diesel::joinable!(capital_shares -> members (member_id));
diesel::joinable!(credit_ledgers -> members (member_id));
diesel::joinable!(financial_entries -> members (member_id));
diesel::joinable!(financial_entries -> orders (order_id));
diesel::joinable!(financial_entries -> payments (payment_id));
diesel::joinable!(financial_entries -> surpluses (surplus_id));
diesel::joinable!(financial_entries -> users (created_by));
diesel::joinable!(kyc_documents -> kyc_verifications (verification_id));
diesel::joinable!(kyc_verifications -> members (member_id));
diesel::joinable!(kyc_verifications -> users (reviewed_by));
diesel::joinable!(magic_link_tokens -> users (user_id));
diesel::joinable!(members -> units (unit_id));
diesel::joinable!(members -> users (user_id));
diesel::joinable!(membership_requests -> units (unit_id));
diesel::joinable!(notifications -> users (user_id));
diesel::joinable!(oauth_identities -> users (user_id));
diesel::joinable!(order_items -> orders (order_id));
diesel::joinable!(order_items -> products (product_id));
diesel::joinable!(orders -> members (member_id));
diesel::joinable!(orders -> units (unit_id));
diesel::joinable!(payments -> capital_shares (capital_share_id));
diesel::joinable!(payments -> members (member_id));
diesel::joinable!(payments -> orders (order_id));
diesel::joinable!(products -> categories (category_id));
diesel::joinable!(products -> suppliers (supplier_id));
diesel::joinable!(products -> units (unit_id));
diesel::joinable!(profiles -> users (user_id));
diesel::joinable!(purchase_request_items -> products (product_id));
diesel::joinable!(purchase_request_items -> purchase_requests (purchase_request_id));
diesel::joinable!(purchase_requests -> users (created_by));
diesel::joinable!(push_devices -> users (user_id));
diesel::joinable!(refresh_tokens -> users (user_id));
diesel::joinable!(roles_permissions -> permissions (permission_id));
diesel::joinable!(roles_permissions -> roles (role_id));
diesel::joinable!(stock_movements -> orders (order_id));
diesel::joinable!(stock_movements -> products (product_id));
diesel::joinable!(stock_movements -> purchase_requests (purchase_request_id));
diesel::joinable!(stock_movements -> users (created_by));
diesel::joinable!(supplier_quote_items -> purchase_request_items (purchase_request_item_id));
diesel::joinable!(supplier_quote_items -> supplier_quotes (quote_id));
diesel::joinable!(supplier_quotes -> purchase_requests (purchase_request_id));
diesel::joinable!(supplier_quotes -> suppliers (supplier_id));
diesel::joinable!(supplier_users -> suppliers (supplier_id));
diesel::joinable!(supplier_users -> users (user_id));
diesel::joinable!(surplus_distributions -> members (member_id));
diesel::joinable!(surplus_distributions -> surpluses (surplus_id));
diesel::joinable!(surpluses -> units (unit_id));
diesel::joinable!(surpluses -> users (approved_by));
diesel::joinable!(users_roles -> roles (role_id));
diesel::joinable!(users_roles -> users (user_id));

diesel::allow_tables_to_appear_in_same_query!(
    api_keys,
    audit_logs,
    capital_shares,
    categories,
    credit_ledgers,
    financial_entries,
    kyc_documents,
    kyc_verifications,
    magic_link_tokens,
    members,
    membership_requests,
    notifications,
    oauth_identities,
    order_items,
    orders,
    payments,
    permissions,
    products,
    profiles,
    purchase_request_items,
    purchase_requests,
    push_devices,
    refresh_tokens,
    roles,
    roles_permissions,
    stock_movements,
    supplier_quote_items,
    supplier_quotes,
    supplier_users,
    suppliers,
    surplus_distributions,
    surpluses,
    units,
    users,
    users_roles,
);
