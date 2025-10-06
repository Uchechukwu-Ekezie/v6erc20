#![cfg_attr(not(feature = "std"), no_std, no_main)]

use ink::prelude::string::String;

#[derive(Debug, PartialEq, Eq)]
#[ink::scale_derive(Encode, Decode, TypeInfo)]
#[allow(clippy::cast_possible_truncation)]
pub enum PSP22Error {
    Custom(String),
    InsufficientBalance,
    InsufficientAllowance,
    ZeroRecipientAddress,
    ZeroSenderAddress,
    SafeTransferCheckFailed(String),
}

#[ink::contract]
mod inkerc20 {
    use super::PSP22Error;
    use ink::prelude::string::{ String, ToString };
    use ink::storage::Mapping;
    use ink::primitives::H160;

    /// Defines the storage of your contract.
    /// Add new fields to the below struct in order
    /// to add new static storage fields to your contract.
    #[ink(storage)]
    pub struct PspCoin {
        /// Total token supply.
        total_supply: u128,
        /// Mapping from owner to number of owned token.
        balances: Mapping<H160, u128>,
        /// Mapping of the token amount which an account is allowed to withdraw
        /// from another account.
        allowances: Mapping<(H160, H160), u128>,
        /// Token name
        name: Option<String>,
        /// Token symbol
        symbol: Option<String>,
        /// Token decimals
        decimals: u8,
    }

    impl PspCoin {
        /// Constructor that initializes the contract with initial supply assigned to the caller.
        #[ink(constructor)]
        pub fn new(
            total_supply: u128,
            name: Option<String>,
            symbol: Option<String>,
            decimals: u8
        ) -> Self {
            let mut balances = Mapping::default();
            let caller = Self::env().caller();
            balances.insert(caller, &total_supply);

            // Self::env().emit_event(Transfer {
            //     from: None,
            //     to: Some(caller),
            //     value: total_supply,
            // });

            Self {
                total_supply,
                balances,
                allowances: Default::default(),
                name,
                symbol,
                decimals,
            }
        }

        /// Simply returns the current value of our `bool`.
        #[ink(constructor)]
        pub fn default() -> Self {
            Self::new(1000000, Some("MyToken".to_string()), Some("MTK".to_string()), 18)
        }

        /// Returns the total token supply.
        #[ink(message)]
        pub fn total_supply(&self) -> u128 {
            self.total_supply
        }

        /// Returns the account balance for the specified `owner`.
        #[ink(message)]
        pub fn balance_of(&self, owner: H160) -> u128 {
            self.balances.get(owner).unwrap_or_default()
        }

        /// Returns the amount which `spender` is still allowed to withdraw from `owner`.
        #[ink(message)]
        pub fn allowance(&self, owner: H160, spender: H160) -> u128 {
            self.allowances.get((owner, spender)).unwrap_or_default()
        }

        /// Transfers `value` amount of tokens from the caller's account to account `to`.
        #[ink(message)]
        pub fn transfer(&mut self, to: H160, value: u128) -> Result<(), PSP22Error> {
            let from = self.env().caller();
            self._transfer_from_to(&from, &to, value)
        }

        /// Transfers `value` tokens on the behalf of `from` to the account `to`.
        #[ink(message)]
        pub fn transfer_from(
            &mut self,
            from: H160,
            to: H160,
            value: u128
        ) -> Result<(), PSP22Error> {
            let caller = self.env().caller();
            let allowance = self.allowance(from, caller);
            if allowance < value {
                return Err(PSP22Error::InsufficientAllowance);
            }
            self._transfer_from_to(&from, &to, value)?;
            self.allowances.insert((from, caller), &allowance.saturating_sub(value));
            Ok(())
        }

        /// Allows `spender` to withdraw from the caller's account multiple times, up to
        /// the total amount of `value`.
        #[ink(message)]
        pub fn approve(&mut self, spender: H160, value: u128) -> Result<(), PSP22Error> {
            let owner = self.env().caller();
            self.allowances.insert((owner, spender), &value);
            // self.env().emit_event(Approval {
            //     owner,
            //     spender,
            //     value,
            // });
            Ok(())
        }

        /// Increases by `delta_value` the allowance granted to `spender` by the caller.
        #[ink(message)]
        pub fn increase_allowance(
            &mut self,
            spender: H160,
            delta_value: u128
        ) -> Result<(), PSP22Error> {
            let owner = self.env().caller();
            let allowance = self.allowance(owner, spender);
            self.approve(spender, allowance.saturating_add(delta_value))
        }

        /// Decreases by `delta_value` the allowance granted to `spender` by the caller.
        #[ink(message)]
        pub fn decrease_allowance(
            &mut self,
            spender: H160,
            delta_value: u128
        ) -> Result<(), PSP22Error> {
            let owner = self.env().caller();
            let allowance = self.allowance(owner, spender);
            if allowance < delta_value {
                return Err(PSP22Error::InsufficientAllowance);
            }
            self.approve(spender, allowance.saturating_sub(delta_value))
        }

        /// Returns the token name.
        #[ink(message)]
        pub fn token_name(&self) -> Option<String> {
            self.name.clone()
        }

        /// Returns the token symbol.
        #[ink(message)]
        pub fn token_symbol(&self) -> Option<String> {
            self.symbol.clone()
        }

        /// Returns the token decimals.
        #[ink(message)]
        pub fn token_decimals(&self) -> u8 {
            self.decimals
        }

        /// Mints `value` tokens to the caller's account.
        #[ink(message)]
        pub fn mint(&mut self, value: u128) -> Result<(), PSP22Error> {
            let caller = self.env().caller();
            let balance = self.balance_of(caller);
            self.balances.insert(caller, &balance.saturating_add(value));
            self.total_supply = self.total_supply.saturating_add(value);
            // self.env().emit_event(Transfer {
            //     from: None,
            //     to: Some(caller),
            //     value,
            // });
            Ok(())
        }

        /// Burns `value` tokens from the caller's account.
        #[ink(message)]
        pub fn burn(&mut self, value: u128) -> Result<(), PSP22Error> {
            let caller = self.env().caller();
            let balance = self.balance_of(caller);
            if balance < value {
                return Err(PSP22Error::InsufficientBalance);
            }
            self.balances.insert(caller, &balance.saturating_sub(value));
            self.total_supply = self.total_supply.saturating_sub(value);
            // self.env().emit_event(Transfer {
            //     from: Some(caller),
            //     to: None,
            //     value,
            // });
            Ok(())
        }

        /// Internal function to transfer tokens.
        fn _transfer_from_to(
            &mut self,
            from: &H160,
            to: &H160,
            value: u128
        ) -> Result<(), PSP22Error> {
            let from_balance = self.balance_of(*from);
            if from_balance < value {
                return Err(PSP22Error::InsufficientBalance);
            }

            self.balances.insert(*from, &from_balance.saturating_sub(value));
            let to_balance = self.balance_of(*to);
            self.balances.insert(*to, &to_balance.saturating_add(value));

            // self.env().emit_event(Transfer {
            //     from: Some(*from),
            //     to: Some(*to),
            //     value,
            // });
            Ok(())
        }
    }
    #[cfg(test)]
    mod tests {
        use super::*;
        use ink::env::test;
        use ink::prelude::string::ToString;

        fn get_default_accounts() -> test::DefaultAccounts {
            test::default_accounts()
        }

        fn get_bob() -> H160 {
            H160::from([2u8; 20])
        }

        fn get_charlie() -> H160 {
            H160::from([3u8; 20])
        }

        #[ink::test]
        fn new_works() {
            let token = PspCoin::new(
                100000,
                Some("MyToken".to_string()),
                Some("MTK".to_string()),
                18
            );
            assert_eq!(token.total_supply(), 100000);
            assert_eq!(token.token_name(), Some("MyToken".to_string()));
            assert_eq!(token.token_symbol(), Some("MTK".to_string()));
            assert_eq!(token.token_decimals(), 18);
        }

        #[ink::test]
        fn default_works() {
            let token = PspCoin::default();
            assert_eq!(token.total_supply(), 1000000);
            assert_eq!(token.token_name(), Some("MyToken".to_string()));
            assert_eq!(token.token_symbol(), Some("MTK".to_string()));
            assert_eq!(token.token_decimals(), 18);
        }

        #[ink::test]
        fn balance_of_works() {
            let accounts = get_default_accounts();
            // Set alice as the caller before creating contract
            test::set_caller(accounts.alice);

            let token = PspCoin::new(
                100000,
                Some("MyToken".to_string()),
                Some("MTK".to_string()),
                18
            );
            let bob = get_bob();

            // Alice (default caller) should have initial supply
            assert_eq!(token.balance_of(accounts.alice), 100000);
            // Bob should have zero balance
            assert_eq!(token.balance_of(bob), 0);
        }

        #[ink::test]
        fn transfer_works() {
            let accounts = get_default_accounts();
            test::set_caller(accounts.alice);

            let mut token = PspCoin::new(
                100000,
                Some("MyToken".to_string()),
                Some("MTK".to_string()),
                18
            );
            let bob = get_bob();

            assert_eq!(token.balance_of(accounts.alice), 100000);
            assert_eq!(token.balance_of(bob), 0);

            assert_eq!(token.transfer(bob, 50000), Ok(()));

            assert_eq!(token.balance_of(accounts.alice), 50000);
            assert_eq!(token.balance_of(bob), 50000);
        }

        #[ink::test]
        fn transfer_insufficient_balance_fails() {
            let mut token = PspCoin::new(
                100,
                Some("MyToken".to_string()),
                Some("MTK".to_string()),
                18
            );
            let bob = get_bob();

            assert_eq!(token.transfer(bob, 200), Err(PSP22Error::InsufficientBalance));
        }

        #[ink::test]
        fn approve_works() {
            let accounts = get_default_accounts();
            test::set_caller(accounts.alice);

            let mut token = PspCoin::new(
                100000,
                Some("MyToken".to_string()),
                Some("MTK".to_string()),
                18
            );
            let bob = get_bob();

            assert_eq!(token.allowance(accounts.alice, bob), 0);
            assert_eq!(token.approve(bob, 50000), Ok(()));
            assert_eq!(token.allowance(accounts.alice, bob), 50000);
        }

        #[ink::test]
        fn transfer_from_works() {
            let accounts = get_default_accounts();
            test::set_caller(accounts.alice);

            let mut token = PspCoin::new(
                100000,
                Some("MyToken".to_string()),
                Some("MTK".to_string()),
                18
            );
            let bob = get_bob();
            let charlie = get_charlie();

            // Approve Bob to spend tokens
            assert_eq!(token.approve(bob, 50000), Ok(()));

            // Set caller to Bob for transfer_from
            test::set_caller(bob);

            // Bob transfers from alice to Charlie
            assert_eq!(token.transfer_from(accounts.alice, charlie, 30000), Ok(()));

            // Check balances
            assert_eq!(token.balance_of(accounts.alice), 70000);
            assert_eq!(token.balance_of(charlie), 30000);
            assert_eq!(token.allowance(accounts.alice, bob), 20000);
        }

        #[ink::test]
        fn transfer_from_insufficient_allowance_fails() {
            let accounts = get_default_accounts();
            test::set_caller(accounts.alice);

            let mut token = PspCoin::new(
                100000,
                Some("MyToken".to_string()),
                Some("MTK".to_string()),
                18
            );
            let bob = get_bob();
            let charlie = get_charlie();

            // Approve Bob for only 1000 tokens
            assert_eq!(token.approve(bob, 1000), Ok(()));

            // Set caller to Bob for transfer_from
            test::set_caller(bob);

            // Bob tries to transfer more than allowed
            assert_eq!(
                token.transfer_from(accounts.alice, charlie, 2000),
                Err(PSP22Error::InsufficientAllowance)
            );
        }

        #[ink::test]
        fn increase_allowance_works() {
            let accounts = get_default_accounts();
            test::set_caller(accounts.alice);

            let mut token = PspCoin::new(
                100000,
                Some("MyToken".to_string()),
                Some("MTK".to_string()),
                18
            );
            let bob = get_bob();

            assert_eq!(token.approve(bob, 1000), Ok(()));
            assert_eq!(token.allowance(accounts.alice, bob), 1000);

            assert_eq!(token.increase_allowance(bob, 500), Ok(()));
            assert_eq!(token.allowance(accounts.alice, bob), 1500);
        }

        #[ink::test]
        fn decrease_allowance_works() {
            let accounts = get_default_accounts();
            test::set_caller(accounts.alice);

            let mut token = PspCoin::new(
                100000,
                Some("MyToken".to_string()),
                Some("MTK".to_string()),
                18
            );
            let bob = get_bob();

            assert_eq!(token.approve(bob, 1000), Ok(()));
            assert_eq!(token.allowance(accounts.alice, bob), 1000);

            assert_eq!(token.decrease_allowance(bob, 300), Ok(()));
            assert_eq!(token.allowance(accounts.alice, bob), 700);
        }

        #[ink::test]
        fn decrease_allowance_insufficient_fails() {
            let mut token = PspCoin::new(
                100000,
                Some("MyToken".to_string()),
                Some("MTK".to_string()),
                18
            );
            let bob = get_bob();

            assert_eq!(token.approve(bob, 500), Ok(()));

            assert_eq!(token.decrease_allowance(bob, 1000), Err(PSP22Error::InsufficientAllowance));
        }

        #[ink::test]
        fn mint_works() {
            let accounts = get_default_accounts();
            test::set_caller(accounts.alice);

            let mut token = PspCoin::new(
                100000,
                Some("MyToken".to_string()),
                Some("MTK".to_string()),
                18
            );

            assert_eq!(token.total_supply(), 100000);
            assert_eq!(token.balance_of(accounts.alice), 100000);

            assert_eq!(token.mint(50000), Ok(()));

            assert_eq!(token.total_supply(), 150000);
            assert_eq!(token.balance_of(accounts.alice), 150000);
        }

        #[ink::test]
        fn burn_works() {
            let accounts = get_default_accounts();
            test::set_caller(accounts.alice);

            let mut token = PspCoin::new(
                100000,
                Some("MyToken".to_string()),
                Some("MTK".to_string()),
                18
            );

            assert_eq!(token.total_supply(), 100000);
            assert_eq!(token.balance_of(accounts.alice), 100000);

            assert_eq!(token.burn(30000), Ok(()));

            assert_eq!(token.total_supply(), 70000);
            assert_eq!(token.balance_of(accounts.alice), 70000);
        }

        #[ink::test]
        fn burn_insufficient_balance_fails() {
            let mut token = PspCoin::new(
                100,
                Some("MyToken".to_string()),
                Some("MTK".to_string()),
                18
            );

            assert_eq!(token.burn(200), Err(PSP22Error::InsufficientBalance));
        }

        #[ink::test]
        fn token_metadata_works() {
            let token = PspCoin::new(
                100000,
                Some("TestToken".to_string()),
                Some("TST".to_string()),
                12
            );

            assert_eq!(token.token_name(), Some("TestToken".to_string()));
            assert_eq!(token.token_symbol(), Some("TST".to_string()));
            assert_eq!(token.token_decimals(), 12);
        }

        #[ink::test]
        fn token_metadata_optional_works() {
            let token = PspCoin::new(100000, None, None, 18);

            assert_eq!(token.token_name(), None);
            assert_eq!(token.token_symbol(), None);
            assert_eq!(token.token_decimals(), 18);
        }
    }
}
