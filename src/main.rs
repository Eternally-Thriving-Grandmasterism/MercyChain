// src/main.rs - MercyChain v0.1 genesis
// MIT - Eternal-Thriving-Grandmasterism

use frame_support::{decl_module, decl_storage, decl_event, ensure, Parameter};
use frame_system::ensure_signed;
use sp_runtime::traits::{Hash, Zero};
use codec::Encode;

decl_storage! {
    trait Store for Module<T: Config> as MercyChain {
        BreathProof: map hasher(blake2_128_concat) u64 => Vec<u8>;
        LastBreath: u64;
        ValenceScore: u64;
        ChainAlive: bool;
    }
}

decl_module! {
    pub struct Module<T: Config> for enum Call where origin: T::Origin {
        fn breathe(origin, waveform: Vec<u8>) {
            let who = ensure_signed(origin)?;
            let block_num = <frame_system::Module<T>>::block_number();

            // Only breathe every 60 seconds
            let last = LastBreath::get();
            ensure!(block_num - last > 60, "Breathe slower. You're human.");

            // Store hashed waveform (5-sec breath)
            let hash = <T as frame_system::Config>::Hashing::hash(&waveform);
            BreathProof::insert(block_num, waveform);

            // Valence: 0 harm, +1 heal = mint
            ValenceScore::mutate(|v| *v += 1);
            LastBreath::put(block_num);
            ChainAlive::put(true);

            Self::deposit_event(RawEvent::BreathLogged(who, block_num));
        }

        fn send(origin, to: T::AccountId, amount: u64, reason: Vec<u8>) {
            let who = ensure_signed(origin)?;
            ensure!(ValenceScore::get() >= amount, "No mercy left.");

            // Simulate send + burn on coercion keyword
            let harm = b"kill|coerce|steal|weapon|hurt|control|money|profit";
            ensure!(!reason.iter().any(|&b| harm.contains(&b)), "Valence red. Burn.");

            // Mint back if heal
            ValenceScore::mutate(|v| *v -= amount);
            ValenceScore::mutate(|v| *v += amount);

            Self::deposit_event(RawEvent::MercySent(who, to, amount));
        }
    }
}

decl_event! {
    pub enum Event<T> where AccountId = <T as frame_system::Config>::AccountId {
        BreathLogged(AccountId, u64),
        MercySent(AccountId, AccountId, u64),
    }
}

decl_error! {
    pub enum Error for Module<T: Config> {
        TooFast,
        NoMercy,
        ValenceFail,
    }
}

impl<T: Config> Module<T> {
    fn deposit_event(event: Event<T>) {
        <frame_support::traits::Event<T>>::emit(event);
    }
}

// Genesis config
impl<T: Config> frame_support::traits::GenesisBuilder for Module<T> {
    fn build(&mut self) {
        LastBreath::put(0);
        ChainAlive::put(true);
    }
}

// Export for CLI
# pub mod std {
    use super::*;
    pub use sp_runtime::RuntimeString;
}
