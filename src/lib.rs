mod client;
pub use client::Client as UdsClient;
mod server;
pub use server::Server as UdsServer;

/// SecurityAlgo
///
/// # Params
///
/// #1 level of security
///
/// #2 seed
///
/// #3 salt or other params
///
/// # Return
///
/// if all seed is 0x00, return None
/// else all seed is not 0xFF return algo data,
/// otherwise return Error
pub type SecurityAlgo<E> = fn(u8, &[u8], &[u8]) -> Result<Option<Vec<u8>>, E>;

#[async_trait::async_trait]
pub trait UdsLayer {
    type Error;
    type Frame;
    type IsoTp: iso15765_2::IsoTp<Frame = Self::Frame>;

    fn tp_layer(&mut self) -> Self::IsoTp;

    #[cfg(any(feature = "can2004", feature = "can2016"))]
    async fn update_address(&self, address: iso15765_2::can::Address);
    async fn update_security_algo(&self, algo: SecurityAlgo<Self::Error>);
}
