use crate::UdsLayer;
use iso14229_1::{request, response, utils::U24, *};

#[async_trait::async_trait]
pub trait Client: UdsLayer {
    async fn add_data_identifier(&self, did: DataIdentifier, length: usize);
    async fn remove_data_identifier(&self, did: DataIdentifier);

    #[cfg(any(feature = "std2006", feature = "std2013"))]
    async fn access_timing_parameter(
        &self,
        r#type: request::TimingParameterAccessType,
        parameter: Vec<u8>,
        suppress_positive: bool,
    ) -> Result<Option<response::AccessTimingParameter>, Self::Error>;

    #[cfg(any(feature = "std2020"))]
    async fn authentication(
        &self,
        auth_task: iso14229_1::AuthenticationTask,
        data: request::Authentication,
    ) -> Result<response::Authentication, Self::Error>;

    async fn communication_control(
        &self,
        ctrl_type: CommunicationCtrlType,
        comm_type: CommunicationType,
        node_id: Option<request::NodeId>,
        suppress_positive: bool,
        #[cfg(any(feature = "can2004", feature = "can2016"))]
        addr_type: iso15765_2::can::AddressType,
    ) -> Result<(), Self::Error>;

    async fn control_dtc_setting(
        &self,
        r#type: DTCSettingType,
        parameter: Vec<u8>,
        suppress_positive: bool,
    ) -> Result<(), Self::Error>;

    async fn ecu_reset(
        &self,
        r#type: ECUResetType,
        suppress_positive: bool,
        #[cfg(any(feature = "can2004", feature = "can2016"))]
        addr_type: iso15765_2::can::AddressType,
    ) -> Result<(), Self::Error>;

    async fn link_control(
        &self,
        r#type: LinkCtrlType,
        data: request::LinkCtrl,
        suppress_positive: bool,
    ) -> Result<(), Self::Error>;

    async fn response_on_event(
        &self,
        data: request::ResponseOnEvent,
    ) -> Result<response::ResponseOnEvent, Self::Error>;

    async fn secured_data_transmit(
        &self,
        apar: AdministrativeParameter,
        signature: SignatureEncryptionCalculation,
        anti_replay_cnt: u16,
        service: u8,
        service_data: Vec<u8>,
        signature_data: Vec<u8>,
    ) -> Result<response::SecuredDataTrans, Self::Error>;

    async fn security_access(&self, level: u8, params: Vec<u8>) -> Result<Vec<u8>, Self::Error>;

    async fn unlock_security_access(
        &self,
        level: u8,
        params: Vec<u8>,
        salt: Vec<u8>,
    ) -> Result<(), Self::Error>;

    async fn session_ctrl(
        &self,
        r#type: SessionType,
        suppress_positive: bool,
        #[cfg(any(feature = "can2004", feature = "can2016"))]
        addr_type: iso15765_2::can::AddressType,
    ) -> Result<(), Self::Error>;

    async fn tester_present(
        &self,
        r#type: TesterPresentType,
        suppress_positive: bool,
        #[cfg(any(feature = "can2004", feature = "can2016"))]
        addr_type: iso15765_2::can::AddressType,
    ) -> Result<(), Self::Error>;

    async fn dynamically_define_data_by_identifier(
        &self,
        r#type: DefinitionType,
        data: request::DynamicallyDefineDID,
        suppress_positive: bool,
    ) -> Result<Option<response::DynamicallyDefineDID>, Self::Error>;

    async fn read_data_by_period_identifier(
        &self,
        mode: request::TransmissionMode,
        did: Vec<u8>,
    ) -> Result<response::ReadDataByPeriodId, Self::Error>;

    async fn read_data_by_identifier(
        &self,
        did: DataIdentifier,
        others: Vec<DataIdentifier>,
    ) -> Result<response::ReadDID, Self::Error>;

    async fn read_memory_by_address(&self, mem_loc: MemoryLocation)
        -> Result<Vec<u8>, Self::Error>;

    async fn read_scaling_data_by_identifier(
        &self,
        did: DataIdentifier,
    ) -> Result<response::ReadScalingDID, Self::Error>;

    async fn write_data_by_identifier(
        &self,
        did: DataIdentifier,
        data: Vec<u8>,
    ) -> Result<(), Self::Error>;

    async fn write_memory_by_address(
        &self,
        alfi: AddressAndLengthFormatIdentifier,
        mem_addr: u128,
        mem_size: u128,
        record: Vec<u8>,
    ) -> Result<response::WriteMemByAddr, Self::Error>;

    async fn clear_dtc_info(
        &self,
        group: U24,
        mem_sel: Option<u8>,
        #[cfg(any(feature = "can2004", feature = "can2016"))]
        addr_type: iso15765_2::can::AddressType,
    ) -> Result<(), Self::Error>;

    async fn read_dtc_info(
        &self,
        r#type: DTCReportType,
        data: request::DTCInfo,
    ) -> Result<response::DTCInfo, Self::Error>;

    async fn io_control(
        &self,
        did: DataIdentifier,
        param: IOCtrlParameter,
        state: Vec<u8>,
        mask: Vec<u8>,
    ) -> Result<response::IOCtrl, Self::Error>;

    async fn routine_control(
        &self,
        r#type: RoutineCtrlType,
        routine_id: u16,
        option_record: Vec<u8>,
    ) -> Result<response::RoutineCtrl, Self::Error>;

    async fn request_download(
        &self,
        alfi: AddressAndLengthFormatIdentifier,
        mem_addr: u128,
        mem_size: u128,
        dfi: Option<DataFormatIdentifier>,
    ) -> Result<response::RequestDownload, Self::Error>;

    #[cfg(any(feature = "std2013", feature = "std2020"))]
    async fn request_file_transfer(
        &self,
        operation: ModeOfOperation,
        data: request::RequestFileTransfer,
    ) -> Result<response::RequestFileTransfer, Self::Error>;

    async fn request_transfer_exit(&self, parameter: Vec<u8>) -> Result<Vec<u8>, Self::Error>;

    async fn request_upload(
        &self,
        alfi: AddressAndLengthFormatIdentifier,
        mem_addr: u128,
        mem_size: u128,
        dfi: Option<DataFormatIdentifier>,
    ) -> Result<response::RequestUpload, Self::Error>;

    async fn transfer_data(
        &self,
        sequence: u8,
        data: Vec<u8>,
    ) -> Result<response::TransferData, Self::Error>;
}
