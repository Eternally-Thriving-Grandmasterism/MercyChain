//! MercyChain Pallet - Proof of Truth via Breath & Valence
//!
//! MIT License - Eternally-Thriving-Grandmasterism

#![cfg_attr(not(feature = "std"), no_std)]

use frame_support::{
    decl_module, decl_storage, decl_event, decl_error,
    ensure, dispatch::DispatchResult, traits::Get,
    Parameter,
};
use frame_system::{self as system, ensure_signed};
use sp_runtime::traits::{Hash, Zero};
use sp_std::prelude::*;
use codec::{Encode, Decode};

#[frame_support::pallet]
pub mod pallet {
    use super::*;
    use frame_support::pallet_prelude::*;
    use frame_system::pallet_prelude::*;

    #[pallet::pallet]
    pub struct Pallet<T>(_);

    #[pallet::config]
    pub trait Config: frame_system::Config {
        type RuntimeEvent: From<Event<Self>> + IsType<<Self as frame_system::Config>::RuntimeEvent>;
        type BreathInterval: Get<BlockNumberFor<Self>>;
    }

    #[pallet::storage]
    #[pallet::getter(fn breath_proof)]
    pub type BreathProof<T: Config> = StorageMap<_, Blake2_128Concat, BlockNumberFor<T>, Vec<u8>, ValueQuery>;

    #[pallet::storage]
    #[pallet::getter(fn last_breath)]
    pub type LastBreath<T: Config> = StorageValue<_, BlockNumberFor<T>, ValueQuery>;

    #[pallet::storage]
    #[pallet::getter(fn valence_score)]
    pub type ValenceScore<T: Config> = StorageValue<_, u64, ValueQuery>;

    #[pallet::storage]
    #[pallet::getter(fn chain_alive)]
    pub type ChainAlive<T: Config> = StorageValue<_, bool, ValueQuery>;

    #[pallet::event]
    #[pallet::generate_deposit(pub(super) fn deposit_event)]
    pub enum Event<T: Config> {
        BreathLogged { who: T::AccountId, block: BlockNumberFor<T> },
        MercySent { from: T::AccountId, to: T::AccountId, amount: u64 },
    }

    #[pallet::error]
    pub enum Error<T> {
        TooFast,
        NoMercyLeft,
        ValenceFail,
    }

    #[pallet::call]
    impl<T: Config> Pallet<T> {
        #[pallet::call_index(0)]
        #[pallet::weight(10_000 + T::DbWeight::get().reads_writes(2, 2))]
        pub fn breathe(origin: OriginFor<T>, waveform: Vec<u8>) -> DispatchResult {
            let who = ensure_signed(origin)?;
            let block_num = <frame_system::Pallet<T>>::block_number();

            let last = LastBreath::<T>::get();
            ensure!(block_num >= last + T::BreathInterval::get(), Error::<T>::TooFast);

            // In real version: verify waveform length ~5s audio hash
            // For genesis: just store
            BreathProof::<T>::insert(block_num, waveform);

            ValenceScore::<T>::mutate(|v| *v = v.saturating_add(1));
            LastBreath::<T>::put(block_num);
            ChainAlive::<T>::put(true);

            Self::deposit_event(Event::BreathLogged { who, block: block_num });
            Ok(())
        }

        #[pallet::call_index(1)]
        #[pallet::weight(10_000 + T::DbWeight::get().reads_writes(3, 3))]
        pub fn send_mercy(
            origin: OriginFor<T>,
            to: T::AccountId,
            amount: u64,
            reason: Vec<u8>,
        ) -> DispatchResult {
            let who = ensure_signed(origin)?;

            ensure!(ValenceScore::<T>::get() >= amount, Error::<T>::NoMercyLeft);

            // Simple coercion filter (expand later with proper NLP hook)
            let harm_keywords = b"kill coerce steal weapon hurt control money profit";
            ensure!(!reason.windows(harm_keywords.len()).any(|w| w == harm_keywords),
                    Error::<T>::ValenceFail);

            ValenceScore::<T>::mutate(|v| *v = v.saturating_sub(amount));
            // In real: transfer logic here (balance pallet integration)

            Self::deposit_event(Event::MercySent { from: who, to, amount });
            Ok(())
        }
    }
}

// Genesis
#[pallet::genesis_config]
pub struct GenesisConfig<T: Config> {
    pub initial_valence: u64,
}

#[cfg(feature = "std")]
impl<T: Config> Default for GenesisConfig<T> {
    fn default() -> Self {
        Self { initial_valence: 1000 }
    }
}

#[pallet::genesis_build]
impl<T: Config> GenesisConfig<T> {
    fn build(&self) {
        LastBreath::<T>::put(Zero::zero());
        ValenceScore::<T>::put(self.initial_valence);
        ChainAlive::<T>::put(true);
    }
}
