use crate::function::key::KeyState;
use crate::function::key::KeyType;
use crate::function::key_store::key_store::KeyStore;
use crate::service::SymmetricKeyManagementParameters;
use crate::service::zeroize::ZeroizeReport;
use crate::service::zeroize::ZeroizeRequest;

impl<Parameters: SymmetricKeyManagementParameters> KeyStore<'_, '_, Parameters> {
    /// CCSDS 354.0-M-1 - 4.3.6.3.3 Wiping of Key Store
    pub fn wipe_key_store(&mut self, _zeroize_request: &ZeroizeRequest) -> ZeroizeReport {
        for key in self.keys.iter_mut() {
            if let KeyType::SessionKey(_) = key.key_type {
                key.set_state(KeyState::Destroyed);
            }
        }

        ZeroizeReport::Successful
    }
}

#[cfg(test)]
mod test {
    use crate::function::key::KeyState;
    use crate::function::key::KeyType;
    use crate::function::test::key_store_fixture;
    use crate::service::zeroize::ZeroizeReport;
    use crate::service::zeroize::ZeroizeRequest;

    #[test]
    fn wipes_session_keys() {
        key_store_fixture!(key_store, false);

        assert_eq!(key_store.activate_initiator_session_keys(&[10]).map(|_| ()), Ok(()));
        assert_eq!(key_store.wipe_key_store(&ZeroizeRequest), ZeroizeReport::Successful);

        for key in key_store.keys() {
            match key.key_type {
                KeyType::SessionKey(_) => assert_eq!((key.state(), key.material() == [0u8; 4]), (KeyState::Destroyed, true)),
                KeyType::MasterKey(_) => assert_eq!((key.state(), key.material() == [0u8; 4]), (KeyState::PreActivation, false)),
            }
        }
    }
}
