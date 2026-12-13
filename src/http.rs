use std::sync::Once;

pub fn client_builder() -> reqwest::ClientBuilder {
    static PROVIDER: Once = Once::new();
    PROVIDER.call_once(|| {
        assert!(
            rustls::crypto::ring::default_provider()
                .install_default()
                .is_ok(),
            "rustls crypto provider was already installed"
        );
    });
    reqwest::Client::builder()
}

#[cfg(test)]
mod tests {
    #[test]
    fn client_builders_share_the_ring_provider() {
        super::client_builder().build().unwrap();
        let provider = rustls::crypto::CryptoProvider::get_default().unwrap();
        let ring = rustls::crypto::ring::default_provider();
        assert!(
            provider
                .kx_groups
                .iter()
                .map(|group| group.name())
                .eq(ring.kx_groups.iter().map(|group| group.name()))
        );
        super::client_builder().https_only(true).build().unwrap();
        assert!(std::sync::Arc::ptr_eq(
            provider,
            rustls::crypto::CryptoProvider::get_default().unwrap()
        ));
    }
}
