use diesel::{Insertable, Queryable, Selectable};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::db::schema::kyc_documents;

crate::smallint_enum! {
    pub enum KycDocumentType {
        NationalId = 1 => "national_id",
        ProofOfAddress = 2 => "proof_of_address",
        Selfie = 3 => "selfie",
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, Queryable, Selectable, ToSchema)]
#[diesel(table_name = kyc_documents)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct KycDocument {
    #[serde(default)]
    pub id: Uuid,
    pub verification_id: Uuid,
    pub document_type: KycDocumentType,
    pub storage_key: String,
    #[serde(with = "crate::utils::wire_time::datetime")]
    pub created_at: OffsetDateTime,
}

#[derive(Serialize, Deserialize, Debug, Clone, Insertable, ToSchema)]
#[diesel(table_name = kyc_documents)]
pub struct NewKycDocument {
    pub verification_id: Uuid,
    pub document_type: KycDocumentType,
    pub storage_key: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_every_column_of_kyc_documents() {
        use diesel::prelude::*;
        let _select =
            kyc_documents::table.select(<KycDocument as diesel::prelude::SelectableHelper<
                diesel::pg::Pg,
            >>::as_select());
    }

    #[test]
    fn document_type_discriminants_match_the_migration() {
        assert_eq!(KycDocumentType::NationalId.as_i16(), 1);
        assert_eq!(KycDocumentType::ProofOfAddress.as_i16(), 2);
        assert_eq!(KycDocumentType::Selfie.as_i16(), 3);
    }
}
