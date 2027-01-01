//! Surplus (sobra) domain service.
//!
//! A cooperative surplus is a period total shared among the members of a unit.
//! The share of each member follows a criterion: the transaction volume they
//! moved in the period, or the capital share they hold. The first piece of this
//! service is the rateio itself: splitting an exact total across weighted
//! members without losing or inventing a single cent.

use uuid::Uuid;

use crate::errors::{AppError, AppResult};

/// Splits `total_cents` across members proportionally to their `weights`
/// (a `member_id` and a non-negative weight each), using the largest remainder
/// method so the shares sum exactly to the total. Every member of `weights`
/// gets a row, even one with a zero weight. Ties in the leftover cents go to
/// the members that appear first.
pub fn allocate_proportional(
    total_cents: i64,
    weights: &[(Uuid, i64)],
) -> AppResult<Vec<(Uuid, i64)>> {
    if total_cents < 0 {
        return Err(AppError::Validation(
            "the surplus total cannot be negative".to_string(),
        ));
    }
    if weights.iter().any(|(_, weight)| *weight < 0) {
        return Err(AppError::Validation(
            "the surplus weight cannot be negative".to_string(),
        ));
    }

    let total = total_cents as i128;
    let sum_weights: i128 = weights.iter().map(|(_, weight)| *weight as i128).sum();

    // Without weight there is no basis for a rateio: a zero total is simply
    // shared as nothing, but a positive one cannot be handed out.
    if sum_weights == 0 {
        if total > 0 {
            return Err(AppError::Validation(
                "a positive surplus cannot be shared with no weight".to_string(),
            ));
        }
        return Ok(weights.iter().map(|(id, _)| (*id, 0)).collect());
    }

    // Exact integer division: every floor share and its fractional remainder.
    // i128 keeps the total x weight product out of i64 overflow.
    let mut members: Vec<(Uuid, i128, i128)> = Vec::with_capacity(weights.len());
    let mut floor_sum = 0i128;
    for (id, weight) in weights {
        let numerator = total * (*weight as i128);
        let floor = numerator / sum_weights;
        floor_sum += floor;
        members.push((*id, floor, numerator % sum_weights));
    }

    // Hand the leftover cents to the largest remainders; ties keep input order.
    let leftover = (total - floor_sum) as usize;
    let mut order: Vec<usize> = (0..members.len()).collect();
    order.sort_by(|&left, &right| {
        members[right]
            .2
            .cmp(&members[left].2)
            .then(left.cmp(&right))
    });
    let mut amounts: Vec<i128> = members.iter().map(|(_, floor, _)| *floor).collect();
    for index in order.iter().take(leftover) {
        amounts[*index] += 1;
    }

    Ok(members
        .into_iter()
        .zip(amounts)
        .map(|((id, _, _), amount)| (id, amount as i64))
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn member(seed: u128) -> Uuid {
        Uuid::from_u128(seed)
    }

    #[test]
    fn splits_an_even_total_equally() {
        let a = member(1);
        let b = member(2);
        let result = allocate_proportional(1000, &[(a, 1), (b, 1)]).unwrap();
        assert_eq!(result, vec![(a, 500), (b, 500)]);
    }

    #[test]
    fn splits_proportionally_to_the_weights() {
        let a = member(1);
        let b = member(2);
        let c = member(3);
        let result = allocate_proportional(1000, &[(a, 1), (b, 2), (c, 1)]).unwrap();
        assert_eq!(result, vec![(a, 250), (b, 500), (c, 250)]);
    }

    #[test]
    fn the_shares_sum_to_the_total_giving_the_remainder_to_the_first() {
        let a = member(1);
        let b = member(2);
        let c = member(3);
        // 100 over 3 does not divide evenly: the leftover cent goes to the
        // first member and the shares still add up to the exact total.
        let result = allocate_proportional(100, &[(a, 1), (b, 1), (c, 1)]).unwrap();
        assert_eq!(result.iter().map(|(_, value)| *value).sum::<i64>(), 100);
        assert_eq!(result, vec![(a, 34), (b, 33), (c, 33)]);
    }

    #[test]
    fn a_zero_total_allocates_nothing_to_everyone() {
        let a = member(1);
        let b = member(2);
        let result = allocate_proportional(0, &[(a, 5), (b, 5)]).unwrap();
        assert_eq!(result, vec![(a, 0), (b, 0)]);
    }

    #[test]
    fn an_empty_weight_list_with_a_zero_total_allocates_nothing() {
        let result = allocate_proportional(0, &[]).unwrap();
        assert!(result.is_empty());
    }

    #[test]
    fn a_zero_weight_member_receives_nothing() {
        let a = member(1);
        let b = member(2);
        let result = allocate_proportional(1000, &[(a, 0), (b, 1)]).unwrap();
        assert_eq!(result, vec![(a, 0), (b, 1000)]);
    }

    #[test]
    fn a_negative_total_is_refused() {
        let a = member(1);
        assert!(allocate_proportional(-1, &[(a, 1)]).is_err());
    }

    #[test]
    fn a_negative_weight_is_refused() {
        let a = member(1);
        assert!(allocate_proportional(100, &[(a, -1)]).is_err());
    }

    #[test]
    fn a_positive_total_with_no_weight_to_share_is_refused() {
        let a = member(1);
        assert!(allocate_proportional(100, &[(a, 0)]).is_err());
        assert!(allocate_proportional(100, &[]).is_err());
    }
}
