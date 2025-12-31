use crate::{mock::*, Error};
use frame_support::{assert_noop, assert_ok};

#[test]
fn create_kitty_works() {
	new_test_ext().execute_with(|| {
		// Create a kitty
		assert_ok!(KittiesModule::create_kitty(Origin::signed(1)));
		
		// Check that kitty counter has been incremented
		assert_eq!(KittiesModule::kitty_cnt(), 1);
		
		// Check that the owner has one kitty
		let kitties_owned = KittiesModule::kitties_owned(1);
		assert_eq!(kitties_owned.len(), 1);
	});
}

#[test]
fn create_multiple_kitties_works() {
	new_test_ext().execute_with(|| {
		// Create three kitties
		assert_ok!(KittiesModule::create_kitty(Origin::signed(1)));
		assert_ok!(KittiesModule::create_kitty(Origin::signed(1)));
		assert_ok!(KittiesModule::create_kitty(Origin::signed(2)));
		
		// Check that kitty counter is correct
		assert_eq!(KittiesModule::kitty_cnt(), 3);
		
		// Check ownership
		assert_eq!(KittiesModule::kitties_owned(1).len(), 2);
		assert_eq!(KittiesModule::kitties_owned(2).len(), 1);
	});
}

#[test]
fn set_price_works() {
	new_test_ext().execute_with(|| {
		// Create a kitty
		assert_ok!(KittiesModule::create_kitty(Origin::signed(1)));
		let kitty_id = KittiesModule::kitties_owned(1)[0];
		
		// Set price
		assert_ok!(KittiesModule::set_price(Origin::signed(1), kitty_id, Some(1000)));
		
		// Check that price is set
		let kitty = KittiesModule::kitties(kitty_id).unwrap();
		assert_eq!(kitty.price, Some(1000));
	});
}

#[test]
fn set_price_fails_for_non_owner() {
	new_test_ext().execute_with(|| {
		// Create a kitty owned by account 1
		assert_ok!(KittiesModule::create_kitty(Origin::signed(1)));
		let kitty_id = KittiesModule::kitties_owned(1)[0];
		
		// Account 2 tries to set price
		assert_noop!(
			KittiesModule::set_price(Origin::signed(2), kitty_id, Some(1000)),
			Error::<Test>::NotKittyOwner
		);
	});
}

#[test]
fn transfer_works() {
	new_test_ext().execute_with(|| {
		// Create a kitty
		assert_ok!(KittiesModule::create_kitty(Origin::signed(1)));
		let kitty_id = KittiesModule::kitties_owned(1)[0];
		
		// Transfer kitty to account 2
		assert_ok!(KittiesModule::transfer(Origin::signed(1), 2, kitty_id));
		
		// Check ownership has changed
		assert_eq!(KittiesModule::kitties_owned(1).len(), 0);
		assert_eq!(KittiesModule::kitties_owned(2).len(), 1);
		assert_eq!(KittiesModule::kitties_owned(2)[0], kitty_id);
		
		// Check that the kitty owner has been updated
		let kitty = KittiesModule::kitties(kitty_id).unwrap();
		assert_eq!(kitty.owner, 2);
	});
}

#[test]
fn transfer_fails_for_non_owner() {
	new_test_ext().execute_with(|| {
		// Create a kitty owned by account 1
		assert_ok!(KittiesModule::create_kitty(Origin::signed(1)));
		let kitty_id = KittiesModule::kitties_owned(1)[0];
		
		// Account 2 tries to transfer the kitty
		assert_noop!(
			KittiesModule::transfer(Origin::signed(2), 3, kitty_id),
			Error::<Test>::NotKittyOwner
		);
	});
}

#[test]
fn transfer_to_self_fails() {
	new_test_ext().execute_with(|| {
		// Create a kitty
		assert_ok!(KittiesModule::create_kitty(Origin::signed(1)));
		let kitty_id = KittiesModule::kitties_owned(1)[0];
		
		// Try to transfer to self
		assert_noop!(
			KittiesModule::transfer(Origin::signed(1), 1, kitty_id),
			Error::<Test>::TransferToSelf
		);
	});
}

#[test]
fn buy_kitty_works() {
	new_test_ext().execute_with(|| {
		// Create a kitty
		assert_ok!(KittiesModule::create_kitty(Origin::signed(1)));
		let kitty_id = KittiesModule::kitties_owned(1)[0];
		
		// Set price
		assert_ok!(KittiesModule::set_price(Origin::signed(1), kitty_id, Some(1000)));
		
		// Buy kitty
		assert_ok!(KittiesModule::buy_kitty(Origin::signed(2), kitty_id, 1000));
		
		// Check ownership has changed
		assert_eq!(KittiesModule::kitties_owned(1).len(), 0);
		assert_eq!(KittiesModule::kitties_owned(2).len(), 1);
		
		// Check that the kitty owner has been updated
		let kitty = KittiesModule::kitties(kitty_id).unwrap();
		assert_eq!(kitty.owner, 2);
		
		// Check that price has been reset
		assert_eq!(kitty.price, None);
	});
}

#[test]
fn buy_kitty_fails_when_not_for_sale() {
	new_test_ext().execute_with(|| {
		// Create a kitty without setting a price
		assert_ok!(KittiesModule::create_kitty(Origin::signed(1)));
		let kitty_id = KittiesModule::kitties_owned(1)[0];
		
		// Try to buy
		assert_noop!(
			KittiesModule::buy_kitty(Origin::signed(2), kitty_id, 1000),
			Error::<Test>::KittyNotForSale
		);
	});
}

#[test]
fn buy_kitty_fails_when_bid_too_low() {
	new_test_ext().execute_with(|| {
		// Create a kitty and set price
		assert_ok!(KittiesModule::create_kitty(Origin::signed(1)));
		let kitty_id = KittiesModule::kitties_owned(1)[0];
		assert_ok!(KittiesModule::set_price(Origin::signed(1), kitty_id, Some(1000)));
		
		// Try to buy with low bid
		assert_noop!(
			KittiesModule::buy_kitty(Origin::signed(2), kitty_id, 500),
			Error::<Test>::KittyBidPriceTooLow
		);
	});
}

#[test]
fn buy_own_kitty_fails() {
	new_test_ext().execute_with(|| {
		// Create a kitty and set price
		assert_ok!(KittiesModule::create_kitty(Origin::signed(1)));
		let kitty_id = KittiesModule::kitties_owned(1)[0];
		assert_ok!(KittiesModule::set_price(Origin::signed(1), kitty_id, Some(1000)));
		
		// Try to buy own kitty
		assert_noop!(
			KittiesModule::buy_kitty(Origin::signed(1), kitty_id, 1000),
			Error::<Test>::BuyerIsKittyOwner
		);
	});
}

#[test]
fn breed_kitty_works() {
	new_test_ext().execute_with(|| {
		// Create two kitties
		assert_ok!(KittiesModule::create_kitty(Origin::signed(1)));
		assert_ok!(KittiesModule::create_kitty(Origin::signed(1)));
		
		let kitty_id_1 = KittiesModule::kitties_owned(1)[0];
		let kitty_id_2 = KittiesModule::kitties_owned(1)[1];
		
		// Breed kitties
		assert_ok!(KittiesModule::breed_kitty(Origin::signed(1), kitty_id_1, kitty_id_2));
		
		// Check that a new kitty was created
		assert_eq!(KittiesModule::kitty_cnt(), 3);
		assert_eq!(KittiesModule::kitties_owned(1).len(), 3);
	});
}

#[test]
fn breed_kitty_fails_when_not_owner() {
	new_test_ext().execute_with(|| {
		// Create two kitties owned by different accounts
		assert_ok!(KittiesModule::create_kitty(Origin::signed(1)));
		assert_ok!(KittiesModule::create_kitty(Origin::signed(2)));
		
		let kitty_id_1 = KittiesModule::kitties_owned(1)[0];
		let kitty_id_2 = KittiesModule::kitties_owned(2)[0];
		
		// Try to breed kitties not owned by the caller
		assert_noop!(
			KittiesModule::breed_kitty(Origin::signed(1), kitty_id_1, kitty_id_2),
			Error::<Test>::NotKittyOwner
		);
	});
}
