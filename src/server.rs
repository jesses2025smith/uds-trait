use crate::UdsLayer;
use iso14229_1::{request::Request, *};

#[async_trait::async_trait]
pub trait Server: UdsLayer {
    async fn service_forever(&mut self, interval_us: u64);
    async fn service_stop(&mut self);

    #[cfg(any(feature = "std2006", feature = "std2013"))]
    async fn access_timing_parameter(
        &self,
        req: Request,
        cfg: &Configuration,
    ) -> Result<(), Self::Error>;

    async fn authentication(&self, req: Request, cfg: &Configuration) -> Result<(), Self::Error>;
    async fn communication_ctrl(
        &self,
        req: Request,
        cfg: &Configuration,
    ) -> Result<(), Self::Error>;
    async fn ctrl_dtc_setting(&self, req: Request, cfg: &Configuration) -> Result<(), Self::Error>;
    async fn ecu_reset(&self, req: Request, cfg: &Configuration) -> Result<(), Self::Error>;
    async fn link_ctrl(&self, req: Request, cfg: &Configuration) -> Result<(), Self::Error>;
    async fn response_on_event(&self, req: Request, cfg: &Configuration)
        -> Result<(), Self::Error>;
    async fn secured_data_trans(
        &self,
        req: Request,
        cfg: &Configuration,
    ) -> Result<(), Self::Error>;
    async fn security_access(&self, req: Request, cfg: &Configuration) -> Result<(), Self::Error>;
    async fn session_ctrl(
        &mut self,
        req: Request,
        cfg: &Configuration,
        data: Vec<u8>,
    ) -> Result<(), Self::Error>;
    async fn tester_present(&self, req: Request, cfg: &Configuration) -> Result<(), Self::Error>;
    async fn dynamically_define_did(
        &self,
        req: Request,
        cfg: &Configuration,
    ) -> Result<(), Self::Error>;
    async fn read_data_by_pid(&self, req: Request, cfg: &Configuration) -> Result<(), Self::Error>;
    async fn read_did(&self, req: Request, cfg: &Configuration) -> Result<(), Self::Error>;
    async fn read_mem_by_addr(&self, req: Request, cfg: &Configuration) -> Result<(), Self::Error>;
    async fn read_scaling_did(&self, req: Request, cfg: &Configuration) -> Result<(), Self::Error>;
    async fn write_did(&mut self, req: Request, cfg: &Configuration) -> Result<(), Self::Error>;
    async fn write_mem_by_addr(&self, req: Request, cfg: &Configuration)
        -> Result<(), Self::Error>;
    async fn clear_diagnostic_info(
        &self,
        req: Request,
        cfg: &Configuration,
    ) -> Result<(), Self::Error>;
    async fn read_dtc_info(&self, req: Request, cfg: &Configuration) -> Result<(), Self::Error>;
    async fn io_ctrl(&self, req: Request, cfg: &Configuration) -> Result<(), Self::Error>;
    async fn routine_ctrl(&self, req: Request, cfg: &Configuration) -> Result<(), Self::Error>;
    async fn request_download(&self, req: Request, cfg: &Configuration) -> Result<(), Self::Error>;
    #[cfg(any(feature = "std2013", feature = "std2020"))]
    async fn request_file_transfer(
        &self,
        req: Request,
        cfg: &Configuration,
    ) -> Result<(), Self::Error>;
    async fn request_transfer_exit(
        &self,
        req: Request,
        cfg: &Configuration,
    ) -> Result<(), Self::Error>;
    async fn request_upload(&self, req: Request, cfg: &Configuration) -> Result<(), Self::Error>;
    async fn transfer_data(&self, req: Request, cfg: &Configuration) -> Result<(), Self::Error>;
}
