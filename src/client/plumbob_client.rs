//! `plumbob::ScdcClient` implementation for [`Scdc`].
//!
//! Each trait method calls one culvert method; culvert's register types are converted to
//! plumbob's at this boundary with the `From` impls below. culvert's own types are
//! unchanged.

use hdmi_hal::scdc::ScdcTransport;
use plumbob::ScdcClient;

use crate::error::ScdcError;
use crate::register::{
    ClearableUpdateFlags, Config0, FfeLevels, FrlConfig, LtpReq, LtpRequests, SourceTestConfig,
    UpdateFlags,
};

use super::Scdc;

/// Typed SCDC access for plumbob's link training state machine.
///
/// `Scdc` does not wait between calls, and does not need to: plumbob's trainer delays
/// between the reads of a wait on the `Delay` it is given, and takes a deadline or cancel
/// signal as a `Cancel` flag.
impl<T: ScdcTransport> ScdcClient for Scdc<T> {
    type Error = ScdcError<T::Error>;

    fn read_flt_ready(&mut self) -> Result<bool, Self::Error> {
        Ok(Scdc::read_status_flags(self)?.flt_ready)
    }

    fn read_update_flags(&mut self) -> Result<plumbob::UpdateFlags, Self::Error> {
        Scdc::read_update_flags(self).map(Into::into)
    }

    fn clear_update_flags(
        &mut self,
        flags: plumbob::ClearableUpdateFlags,
    ) -> Result<(), Self::Error> {
        Scdc::clear_update_flags(self, flags.into())
    }

    fn read_ltp_requests(&mut self) -> Result<plumbob::LtpRequests, Self::Error> {
        Scdc::read_ltp_requests(self).map(Into::into)
    }

    fn read_source_test_config(&mut self) -> Result<plumbob::SourceTestConfig, Self::Error> {
        Scdc::read_source_test_config(self).map(Into::into)
    }

    fn write_config_0_defaults(&mut self) -> Result<(), Self::Error> {
        Scdc::write_config_0(self, Config0::default())
    }

    fn write_frl_config(&mut self, config: plumbob::FrlConfig) -> Result<(), Self::Error> {
        Scdc::write_frl_config(self, config.into())
    }
}

/// The client lent to a trainer, so it can be used again afterwards without being moved
/// back out. Each method is `Scdc<T>`'s.
impl<T: ScdcTransport> ScdcClient for &mut Scdc<T> {
    type Error = ScdcError<T::Error>;

    fn read_flt_ready(&mut self) -> Result<bool, Self::Error> {
        ScdcClient::read_flt_ready(&mut **self)
    }

    fn read_update_flags(&mut self) -> Result<plumbob::UpdateFlags, Self::Error> {
        ScdcClient::read_update_flags(&mut **self)
    }

    fn clear_update_flags(
        &mut self,
        flags: plumbob::ClearableUpdateFlags,
    ) -> Result<(), Self::Error> {
        ScdcClient::clear_update_flags(&mut **self, flags)
    }

    fn read_ltp_requests(&mut self) -> Result<plumbob::LtpRequests, Self::Error> {
        ScdcClient::read_ltp_requests(&mut **self)
    }

    fn read_source_test_config(&mut self) -> Result<plumbob::SourceTestConfig, Self::Error> {
        ScdcClient::read_source_test_config(&mut **self)
    }

    fn write_config_0_defaults(&mut self) -> Result<(), Self::Error> {
        ScdcClient::write_config_0_defaults(&mut **self)
    }

    fn write_frl_config(&mut self, config: plumbob::FrlConfig) -> Result<(), Self::Error> {
        ScdcClient::write_frl_config(&mut **self, config)
    }
}

impl From<LtpReq> for plumbob::LtpReq {
    fn from(req: LtpReq) -> Self {
        match req {
            LtpReq::None => Self::None,
            LtpReq::AllOnes => Self::AllOnes,
            LtpReq::AllZeros => Self::AllZeros,
            LtpReq::NyquistClock => Self::NyquistClock,
            LtpReq::DdeCompliance => Self::DdeCompliance,
            LtpReq::Lfsr0 => Self::Lfsr0,
            LtpReq::Lfsr1 => Self::Lfsr1,
            LtpReq::Lfsr2 => Self::Lfsr2,
            LtpReq::Lfsr3 => Self::Lfsr3,
            LtpReq::FfeChange => Self::FfeChange,
            LtpReq::RateChange => Self::RateChange,
            LtpReq::Reserved(value) => Self::Reserved(value),
        }
    }
}

impl From<LtpRequests> for plumbob::LtpRequests {
    fn from(requests: LtpRequests) -> Self {
        Self::new(
            requests.lane0.into(),
            requests.lane1.into(),
            requests.lane2.into(),
            requests.lane3.into(),
        )
    }
}

/// Field for field: plumbob's `UpdateFlags` mirrors culvert's.
impl From<UpdateFlags> for plumbob::UpdateFlags {
    fn from(flags: UpdateFlags) -> Self {
        Self::new(
            flags.status_update,
            flags.ced_update,
            flags.rr_test,
            flags.source_test_update,
            flags.frl_start,
            flags.flt_update,
            flags.rsed_update,
        )
    }
}

/// Field for field: plumbob's `ClearableUpdateFlags` mirrors culvert's.
impl From<plumbob::ClearableUpdateFlags> for ClearableUpdateFlags {
    fn from(flags: plumbob::ClearableUpdateFlags) -> Self {
        ClearableUpdateFlags::new(
            flags.status_update,
            flags.ced_update,
            flags.source_test_update,
            flags.frl_start,
            flags.flt_update,
            flags.rsed_update,
        )
    }
}

/// Field for field: plumbob's `SourceTestConfig` mirrors culvert's.
impl From<SourceTestConfig> for plumbob::SourceTestConfig {
    fn from(config: SourceTestConfig) -> Self {
        Self::new(
            config.txffe_pre_shoot_only,
            config.txffe_de_emphasis_only,
            config.txffe_no_ffe,
            config.flt_no_timeout,
            config.dsc_frl_max,
            config.frl_max,
        )
    }
}

impl From<plumbob::FrlConfig> for FrlConfig {
    fn from(config: plumbob::FrlConfig) -> Self {
        FrlConfig {
            frl_rate: config.frl_rate,
            // plumbob's levels are 0–7, which culvert's `FfeLevels` always accepts.
            ffe_levels: FfeLevels::new(config.ffe_levels.value()).unwrap_or_default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::Scdc;
    use super::super::test_transport::TestTransport;
    use crate::error::{ProtocolError, ScdcError};
    use display_types::HdmiForumFrl;
    use plumbob::{
        ClearableUpdateFlags, FfeLevels, FrlConfig, LtpReq, LtpRequests, ScdcClient,
        SourceTestConfig, UpdateFlags,
    };

    fn scdc_with(regs: &[(u8, u8)]) -> Scdc<TestTransport> {
        let mut t = TestTransport::new();
        for &(addr, value) in regs {
            t.set(addr, value);
        }
        Scdc::new(t)
    }

    // --- read_flt_ready: Status_Flags_0 (0x40) bit 6

    #[test]
    fn read_flt_ready_reads_status_flags_0_bit_6() {
        assert!(ScdcClient::read_flt_ready(&mut scdc_with(&[(0x40, 0x40)])).unwrap());
        assert!(!ScdcClient::read_flt_ready(&mut scdc_with(&[(0x40, 0xBF)])).unwrap());
    }

    // --- read_update_flags: Update_0 (0x10), all seven flags

    #[test]
    fn read_update_flags_maps_every_flag() {
        let read = |byte| ScdcClient::read_update_flags(&mut scdc_with(&[(0x10, byte)])).unwrap();
        let flag = |n: usize| {
            let b = |i| i == n;
            UpdateFlags::new(b(0), b(1), b(2), b(3), b(4), b(5), b(6))
        };
        for n in 0..7 {
            assert_eq!(read(1 << n), flag(n), "bit {n}");
        }
        assert_eq!(
            read(0x7F),
            UpdateFlags::new(true, true, true, true, true, true, true)
        );
        // Bit 7 is reserved.
        assert_eq!(read(0x80), UpdateFlags::default());
    }

    // --- clear_update_flags: write 1 to clear, only the given flags

    #[test]
    fn clear_update_flags_writes_each_given_bit() {
        let clear = |flags| {
            let mut scdc = Scdc::new(TestTransport::new());
            ScdcClient::clear_update_flags(&mut scdc, flags).unwrap();
            scdc.into_transport().get(0x10)
        };
        // Bit order without RR_Test (bit 2), which has no field.
        for (n, bit) in [0, 1, 3, 4, 5, 6].into_iter().enumerate() {
            let b = |i| i == n;
            let flags = ClearableUpdateFlags::new(b(0), b(1), b(2), b(3), b(4), b(5));
            assert_eq!(clear(flags), 1 << bit, "bit {bit}");
        }
        assert_eq!(clear(ClearableUpdateFlags::default()), 0x00);
    }

    // --- read_ltp_requests: Status_Flags_1/2 (0x41/0x42), one nibble per lane

    #[test]
    fn read_ltp_requests_maps_each_lane() {
        let mut scdc = scdc_with(&[(0x41, 0x65), (0x42, 0x87)]);
        assert_eq!(
            ScdcClient::read_ltp_requests(&mut scdc).unwrap(),
            LtpRequests::new(LtpReq::Lfsr0, LtpReq::Lfsr1, LtpReq::Lfsr2, LtpReq::Lfsr3)
        );
    }

    #[test]
    fn read_ltp_requests_maps_every_request_value() {
        let cases = [
            (0x0, LtpReq::None),
            (0x1, LtpReq::AllOnes),
            (0x2, LtpReq::AllZeros),
            (0x3, LtpReq::NyquistClock),
            (0x4, LtpReq::DdeCompliance),
            (0x5, LtpReq::Lfsr0),
            (0x6, LtpReq::Lfsr1),
            (0x7, LtpReq::Lfsr2),
            (0x8, LtpReq::Lfsr3),
            (0xE, LtpReq::FfeChange),
            (0xF, LtpReq::RateChange),
        ];
        for (nibble, expected) in cases {
            let requests =
                ScdcClient::read_ltp_requests(&mut scdc_with(&[(0x41, nibble)])).unwrap();
            assert_eq!(requests.lane0, expected, "{nibble:#x}");
        }
    }

    #[test]
    fn read_ltp_requests_passes_undefined_values_on() {
        let requests = ScdcClient::read_ltp_requests(&mut scdc_with(&[(0x42, 0x90)])).unwrap();
        assert_eq!(requests.lane3, LtpReq::Reserved(0x9));
        assert_eq!(requests.lane2, LtpReq::None);
    }

    // --- read_source_test_config: Source_Test_Configuration (0x35), all six bits

    #[test]
    fn read_source_test_config_maps_every_bit() {
        let read =
            |byte| ScdcClient::read_source_test_config(&mut scdc_with(&[(0x35, byte)])).unwrap();
        // Bits 1–3 and 5–7, in the order of the fields; bits 0 and 4 are reserved.
        for (n, bit) in [1, 2, 3, 5, 6, 7].into_iter().enumerate() {
            let b = |i| i == n;
            let expected = SourceTestConfig::new(b(0), b(1), b(2), b(3), b(4), b(5));
            assert_eq!(read(1 << bit), expected, "bit {bit}");
        }
        assert_eq!(read(0x11), SourceTestConfig::default());
    }

    // --- write_config_0_defaults: Config_0 (0x30) cleared

    #[test]
    fn write_config_0_defaults_clears_config_0() {
        let mut scdc = scdc_with(&[(0x30, 0xFF)]);
        ScdcClient::write_config_0_defaults(&mut scdc).unwrap();
        assert_eq!(scdc.into_transport().get(0x30), 0x00);
    }

    // --- write_frl_config: Config_1 (0x31), rate in bits 3:0, FFE levels in bits 7:4

    #[test]
    fn write_frl_config_encodes_rate_and_ffe_levels() {
        let mut scdc = Scdc::new(TestTransport::new());
        ScdcClient::write_frl_config(
            &mut scdc,
            FrlConfig::new(HdmiForumFrl::Rate12Gbps4Lanes, FfeLevels::new(3).unwrap()),
        )
        .unwrap();
        assert_eq!(scdc.into_transport().get(0x31), 0x36);
    }

    #[test]
    fn write_frl_config_turns_frl_off() {
        let mut scdc = scdc_with(&[(0x31, 0x36)]);
        ScdcClient::write_frl_config(
            &mut scdc,
            FrlConfig::new(HdmiForumFrl::NotSupported, FfeLevels::default()),
        )
        .unwrap();
        assert_eq!(scdc.into_transport().get(0x31), 0x00);
    }

    #[test]
    fn write_frl_config_keeps_culverts_rate_check() {
        // plumbob limits levels per rate itself; culvert still rejects a level above it.
        let mut scdc = Scdc::new(TestTransport::new());
        let result = ScdcClient::write_frl_config(
            &mut scdc,
            FrlConfig::new(HdmiForumFrl::Rate6Gbps4Lanes, FfeLevels::MAX),
        );
        assert!(matches!(
            result,
            Err(ScdcError::Protocol(ProtocolError::FfeLevelsOutOfRange {
                levels: 7,
                ..
            }))
        ));
    }

    // --- the borrowed client: each method forwards to `Scdc<T>`'s

    /// Calls every method through `C`, so that a borrow is called through its own impl.
    fn call_every_method<C: ScdcClient>(mut client: C) {
        assert!(!client.read_flt_ready().ok().unwrap());
        assert!(client.read_update_flags().ok().unwrap().flt_update);
        let requests = client.read_ltp_requests().ok().unwrap();
        assert_eq!(requests.lane0, LtpReq::Lfsr0);
        assert!(
            client
                .read_source_test_config()
                .ok()
                .unwrap()
                .flt_no_timeout
        );
        client.write_config_0_defaults().ok().unwrap();
        client
            .clear_update_flags(ClearableUpdateFlags::new(
                false, false, false, true, false, false,
            ))
            .ok()
            .unwrap();
        // Not the rate and levels the training tests use.
        client
            .write_frl_config(FrlConfig::new(
                HdmiForumFrl::Rate6Gbps4Lanes,
                FfeLevels::new(2).unwrap(),
            ))
            .ok()
            .unwrap();
    }

    #[test]
    fn a_borrowed_client_forwards_every_method() {
        let mut scdc = scdc_with(&[
            (0x10, 0x20),
            (0x30, 0xFF),
            (0x35, 0x20),
            (0x40, 0x00),
            (0x41, 0x05),
        ]);
        call_every_method(&mut scdc);
        let transport = scdc.into_transport();
        assert_eq!(transport.get(0x30), 0x00);
        assert_eq!(transport.get(0x31), 0x23);
        // `FRL_start` written to clear it, over the `FLT_update` the transport held.
        assert_eq!(transport.get(0x10), 0x10);
    }

    #[test]
    fn a_borrowed_client_reads_flt_ready_set() {
        // The other state from the test above, so neither constant passes.
        fn read<C: ScdcClient>(mut client: C) -> bool {
            client.read_flt_ready().ok().unwrap()
        }
        assert!(read(&mut scdc_with(&[(0x40, 0x40)])));
    }

    /// Every method through `C` returns the transport's error.
    fn every_method_fails<C: ScdcClient<Error = ScdcError<()>>>(mut client: C) {
        let failed = |error| matches!(error, ScdcError::Transport(()));
        assert!(client.read_flt_ready().is_err_and(failed));
        assert!(client.read_update_flags().is_err_and(failed));
        assert!(
            client
                .clear_update_flags(ClearableUpdateFlags::default())
                .is_err_and(failed)
        );
        assert!(client.read_ltp_requests().is_err_and(failed));
        assert!(client.read_source_test_config().is_err_and(failed));
        assert!(client.write_config_0_defaults().is_err_and(failed));
        assert!(
            client
                .write_frl_config(FrlConfig::new(
                    HdmiForumFrl::Rate6Gbps4Lanes,
                    FfeLevels::default()
                ))
                .is_err_and(failed)
        );
    }

    #[test]
    fn a_borrowed_client_returns_transport_errors() {
        every_method_fails(&mut Scdc::new(TestTransport::failing_after(0)));
    }

    // --- transport errors

    #[test]
    fn transport_errors_are_returned() {
        let fails = || Scdc::new(TestTransport::failing_after(0));
        assert!(matches!(
            ScdcClient::read_flt_ready(&mut fails()),
            Err(ScdcError::Transport(()))
        ));
        assert!(
            ScdcClient::read_update_flags(&mut fails())
                .is_err_and(|error| matches!(error, ScdcError::Transport(())))
        );
        assert!(
            ScdcClient::clear_update_flags(&mut fails(), ClearableUpdateFlags::default())
                .is_err_and(|error| matches!(error, ScdcError::Transport(())))
        );
        assert!(
            ScdcClient::read_ltp_requests(&mut fails())
                .is_err_and(|error| matches!(error, ScdcError::Transport(())))
        );
        assert!(
            ScdcClient::read_source_test_config(&mut fails())
                .is_err_and(|error| matches!(error, ScdcError::Transport(())))
        );
        assert!(
            ScdcClient::write_config_0_defaults(&mut fails())
                .is_err_and(|error| matches!(error, ScdcError::Transport(())))
        );
        assert!(
            ScdcClient::write_frl_config(
                &mut fails(),
                FrlConfig::new(HdmiForumFrl::Rate6Gbps4Lanes, FfeLevels::default())
            )
            .is_err_and(|error| matches!(error, ScdcError::Transport(())))
        );
    }
}
