/// CCSDS 232.1-B-2 - 5.1.12 FOP_Sliding_Window_Width (K)
pub const FOP_SLIDING_WINDOW_WIDTH_MINIMUM: u8 = 1;

/// CCSDS 232.1-B-2 - 5.1.12 FOP_Sliding_Window_Width (K)
pub const FOP_SLIDING_WINDOW_WIDTH_MAXIMUM: u8 = 255;

/// CCSDS 232.1-B-2 - 7.3 FARM-1 Managed Parameters
pub const FARM_SLIDING_WINDOW_WIDTH_RETRANSMISSION_ALLOWED_MINIMUM: u16 = 2;

/// CCSDS 232.1-B-2 - 7.3 FARM-1 Managed Parameters
pub const FARM_SLIDING_WINDOW_WIDTH_RETRANSMISSION_ALLOWED_MAXIMUM: u16 = 254;

/// CCSDS 232.1-B-2 - 7.3 FARM-1 Managed Parameters
pub const FARM_SLIDING_WINDOW_WIDTH_RETRANSMISSION_NOT_ALLOWED_MINIMUM: u16 = 1;

/// CCSDS 232.1-B-2 - 7.3 FARM-1 Managed Parameters
pub const FARM_SLIDING_WINDOW_WIDTH_RETRANSMISSION_NOT_ALLOWED_MAXIMUM: u16 = 256;

/// CCSDS 232.1-B-2 - 7.3 FARM-1 Managed Parameters
pub const FARM_POSITIVE_WINDOW_WIDTH_MINIMUM: u16 = 1;

/// CCSDS 232.1-B-2 - 7.3 FARM-1 Managed Parameters
pub const FARM_POSITIVE_WINDOW_WIDTH_MAXIMUM: u16 = 256;

/// CCSDS 232.1-B-2 - 7.3 FARM-1 Managed Parameters
pub const FARM_NEGATIVE_WINDOW_WIDTH_MAXIMUM: u8 = 127;

/// CCSDS 232.1-B-2 - 5.1.10.3 Timeout_Type (TT)
pub const TIMEOUT_TYPE_ALERT: u8 = 0;

/// CCSDS 232.1-B-2 - 5.1.10.3 Timeout_Type (TT)
pub const TIMEOUT_TYPE_SUSPEND: u8 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ManagedParametersError {
    InvalidFopSlidingWindowWidth,
    InvalidFarmSlidingWindowWidth,
    InvalidFarmPositiveWindowWidth,
    InvalidFarmNegativeWindowWidth,
}

/// CCSDS 232.1-B-2 - 5.1.10.3 Timeout_Type (TT)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeoutType {
    Alert,
    Suspend,
}

impl TryFrom<u8> for TimeoutType {
    type Error = u8;

    /// CCSDS 232.1-B-2 - 5.1.10.3 Timeout_Type (TT)
    fn try_from(timeout_type: u8) -> Result<Self, Self::Error> {
        match timeout_type {
            TIMEOUT_TYPE_ALERT => Ok(TimeoutType::Alert),
            TIMEOUT_TYPE_SUSPEND => Ok(TimeoutType::Suspend),
            _ => Err(timeout_type),
        }
    }
}

impl From<TimeoutType> for u8 {
    /// CCSDS 232.1-B-2 - 5.1.10.3 Timeout_Type (TT)
    fn from(timeout_type: TimeoutType) -> u8 {
        match timeout_type {
            TimeoutType::Alert => TIMEOUT_TYPE_ALERT,
            TimeoutType::Suspend => TIMEOUT_TYPE_SUSPEND,
        }
    }
}

/// CCSDS 232.1-B-2 - 6.1.8.3 FARM_Positive_Window_Width (PW) and FARM_Negative_Window_Width (NW)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TypeAdFrameRetransmission {
    Allowed,
    NotAllowed,
}

/// CCSDS 232.1-B-2 - 7.2 FOP-1 Managed Parameters
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrameOperationProcedureManagedParameters {
    pub timer_initial_value: u32,
    pub transmission_limit: u32,
    pub fop_sliding_window_width: u8,
    pub timeout_type: TimeoutType,
}

impl FrameOperationProcedureManagedParameters {
    /// CCSDS 232.1-B-2 - 7.2 FOP-1 Managed Parameters
    pub fn validate(&self) -> Result<(), ManagedParametersError> {
        if self.fop_sliding_window_width < FOP_SLIDING_WINDOW_WIDTH_MINIMUM {
            return Err(ManagedParametersError::InvalidFopSlidingWindowWidth);
        }

        Ok(())
    }
}

/// CCSDS 232.1-B-2 - 7.3 FARM-1 Managed Parameters
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrameAcceptanceAndReportingMechanismManagedParameters {
    pub type_ad_frame_retransmission: TypeAdFrameRetransmission,
    pub farm_sliding_window_width: u16,
    pub farm_positive_window_width: u16,
    pub farm_negative_window_width: u8,
    pub communications_link_control_word_reporting_period: u32,
}

impl FrameAcceptanceAndReportingMechanismManagedParameters {
    /// CCSDS 232.1-B-2 - 7.3 FARM-1 Managed Parameters
    pub fn validate(&self) -> Result<(), ManagedParametersError> {
        let farm_sliding_window_width = self.farm_sliding_window_width;
        let farm_positive_window_width = self.farm_positive_window_width;
        let farm_negative_window_width = self.farm_negative_window_width;

        match self.type_ad_frame_retransmission {
            TypeAdFrameRetransmission::Allowed => {
                if !(FARM_SLIDING_WINDOW_WIDTH_RETRANSMISSION_ALLOWED_MINIMUM..=FARM_SLIDING_WINDOW_WIDTH_RETRANSMISSION_ALLOWED_MAXIMUM).contains(&farm_sliding_window_width) || !farm_sliding_window_width.is_multiple_of(2) {
                    return Err(ManagedParametersError::InvalidFarmSlidingWindowWidth);
                }

                let half_farm_sliding_window_width = farm_sliding_window_width / 2;

                if farm_positive_window_width != half_farm_sliding_window_width {
                    return Err(ManagedParametersError::InvalidFarmPositiveWindowWidth);
                }

                let farm_negative_window_width = u16::from(farm_negative_window_width);

                if farm_negative_window_width != half_farm_sliding_window_width {
                    return Err(ManagedParametersError::InvalidFarmNegativeWindowWidth);
                }
            },
            TypeAdFrameRetransmission::NotAllowed => {
                if !(FARM_SLIDING_WINDOW_WIDTH_RETRANSMISSION_NOT_ALLOWED_MINIMUM..=FARM_SLIDING_WINDOW_WIDTH_RETRANSMISSION_NOT_ALLOWED_MAXIMUM).contains(&farm_sliding_window_width) {
                    return Err(ManagedParametersError::InvalidFarmSlidingWindowWidth);
                }

                if !(FARM_POSITIVE_WINDOW_WIDTH_MINIMUM..=FARM_POSITIVE_WINDOW_WIDTH_MAXIMUM).contains(&farm_positive_window_width) || farm_positive_window_width > farm_sliding_window_width {
                    return Err(ManagedParametersError::InvalidFarmPositiveWindowWidth);
                }

                if farm_negative_window_width > FARM_NEGATIVE_WINDOW_WIDTH_MAXIMUM {
                    return Err(ManagedParametersError::InvalidFarmNegativeWindowWidth);
                }
            },
        }

        Ok(())
    }
}

#[cfg(test)]
mod test {
    use crate::function::managed_parameters::FrameAcceptanceAndReportingMechanismManagedParameters;
    use crate::function::managed_parameters::FrameOperationProcedureManagedParameters;
    use crate::function::managed_parameters::ManagedParametersError;
    use crate::function::managed_parameters::TimeoutType;
    use crate::function::managed_parameters::TypeAdFrameRetransmission;

    #[test]
    fn converts_timeout_type() {
        assert_eq!(TimeoutType::try_from(0), Ok(TimeoutType::Alert));
        assert_eq!(TimeoutType::try_from(1), Ok(TimeoutType::Suspend));
        assert_eq!(TimeoutType::try_from(2), Err(2));
        assert_eq!(u8::from(TimeoutType::Alert), 0);
        assert_eq!(u8::from(TimeoutType::Suspend), 1);
    }

    #[test]
    fn validates_frame_operation_procedure_managed_parameters() {
        assert!(FrameOperationProcedureManagedParameters { timer_initial_value: 10, transmission_limit: 3, fop_sliding_window_width: 1, timeout_type: TimeoutType::Alert }.validate().is_ok());
        assert!(FrameOperationProcedureManagedParameters { timer_initial_value: 10, transmission_limit: 3, fop_sliding_window_width: 255, timeout_type: TimeoutType::Suspend }.validate().is_ok());
        assert_eq!(FrameOperationProcedureManagedParameters { timer_initial_value: 10, transmission_limit: 3, fop_sliding_window_width: 0, timeout_type: TimeoutType::Alert }.validate(), Err(ManagedParametersError::InvalidFopSlidingWindowWidth));
    }

    #[test]
    fn validates_retransmission_allowed_farm_managed_parameters() {
        assert!(FrameAcceptanceAndReportingMechanismManagedParameters { type_ad_frame_retransmission: TypeAdFrameRetransmission::Allowed, farm_sliding_window_width: 2, farm_positive_window_width: 1, farm_negative_window_width: 1, communications_link_control_word_reporting_period: 0 }.validate().is_ok());
        assert!(FrameAcceptanceAndReportingMechanismManagedParameters { type_ad_frame_retransmission: TypeAdFrameRetransmission::Allowed, farm_sliding_window_width: 254, farm_positive_window_width: 127, farm_negative_window_width: 127, communications_link_control_word_reporting_period: 0 }.validate().is_ok());
        assert_eq!(FrameAcceptanceAndReportingMechanismManagedParameters { type_ad_frame_retransmission: TypeAdFrameRetransmission::Allowed, farm_sliding_window_width: 0, farm_positive_window_width: 0, farm_negative_window_width: 0, communications_link_control_word_reporting_period: 0 }.validate(), Err(ManagedParametersError::InvalidFarmSlidingWindowWidth));
        assert_eq!(FrameAcceptanceAndReportingMechanismManagedParameters { type_ad_frame_retransmission: TypeAdFrameRetransmission::Allowed, farm_sliding_window_width: 3, farm_positive_window_width: 1, farm_negative_window_width: 1, communications_link_control_word_reporting_period: 0 }.validate(), Err(ManagedParametersError::InvalidFarmSlidingWindowWidth));
        assert_eq!(FrameAcceptanceAndReportingMechanismManagedParameters { type_ad_frame_retransmission: TypeAdFrameRetransmission::Allowed, farm_sliding_window_width: 256, farm_positive_window_width: 128, farm_negative_window_width: 127, communications_link_control_word_reporting_period: 0 }.validate(), Err(ManagedParametersError::InvalidFarmSlidingWindowWidth));
        assert_eq!(FrameAcceptanceAndReportingMechanismManagedParameters { type_ad_frame_retransmission: TypeAdFrameRetransmission::Allowed, farm_sliding_window_width: 10, farm_positive_window_width: 4, farm_negative_window_width: 5, communications_link_control_word_reporting_period: 0 }.validate(), Err(ManagedParametersError::InvalidFarmPositiveWindowWidth));
        assert_eq!(FrameAcceptanceAndReportingMechanismManagedParameters { type_ad_frame_retransmission: TypeAdFrameRetransmission::Allowed, farm_sliding_window_width: 10, farm_positive_window_width: 5, farm_negative_window_width: 4, communications_link_control_word_reporting_period: 0 }.validate(), Err(ManagedParametersError::InvalidFarmNegativeWindowWidth));
    }

    #[test]
    fn validates_retransmission_not_allowed_farm_managed_parameters() {
        assert!(FrameAcceptanceAndReportingMechanismManagedParameters { type_ad_frame_retransmission: TypeAdFrameRetransmission::NotAllowed, farm_sliding_window_width: 1, farm_positive_window_width: 1, farm_negative_window_width: 0, communications_link_control_word_reporting_period: 0 }.validate().is_ok());
        assert!(FrameAcceptanceAndReportingMechanismManagedParameters { type_ad_frame_retransmission: TypeAdFrameRetransmission::NotAllowed, farm_sliding_window_width: 256, farm_positive_window_width: 256, farm_negative_window_width: 0, communications_link_control_word_reporting_period: 0 }.validate().is_ok());
        assert!(FrameAcceptanceAndReportingMechanismManagedParameters { type_ad_frame_retransmission: TypeAdFrameRetransmission::NotAllowed, farm_sliding_window_width: 255, farm_positive_window_width: 200, farm_negative_window_width: 55, communications_link_control_word_reporting_period: 0 }.validate().is_ok());
        assert_eq!(FrameAcceptanceAndReportingMechanismManagedParameters { type_ad_frame_retransmission: TypeAdFrameRetransmission::NotAllowed, farm_sliding_window_width: 0, farm_positive_window_width: 1, farm_negative_window_width: 0, communications_link_control_word_reporting_period: 0 }.validate(), Err(ManagedParametersError::InvalidFarmSlidingWindowWidth));
        assert_eq!(FrameAcceptanceAndReportingMechanismManagedParameters { type_ad_frame_retransmission: TypeAdFrameRetransmission::NotAllowed, farm_sliding_window_width: 257, farm_positive_window_width: 1, farm_negative_window_width: 0, communications_link_control_word_reporting_period: 0 }.validate(), Err(ManagedParametersError::InvalidFarmSlidingWindowWidth));
        assert_eq!(FrameAcceptanceAndReportingMechanismManagedParameters { type_ad_frame_retransmission: TypeAdFrameRetransmission::NotAllowed, farm_sliding_window_width: 10, farm_positive_window_width: 0, farm_negative_window_width: 0, communications_link_control_word_reporting_period: 0 }.validate(), Err(ManagedParametersError::InvalidFarmPositiveWindowWidth));
        assert_eq!(FrameAcceptanceAndReportingMechanismManagedParameters { type_ad_frame_retransmission: TypeAdFrameRetransmission::NotAllowed, farm_sliding_window_width: 10, farm_positive_window_width: 11, farm_negative_window_width: 0, communications_link_control_word_reporting_period: 0 }.validate(), Err(ManagedParametersError::InvalidFarmPositiveWindowWidth));
        assert_eq!(FrameAcceptanceAndReportingMechanismManagedParameters { type_ad_frame_retransmission: TypeAdFrameRetransmission::NotAllowed, farm_sliding_window_width: 10, farm_positive_window_width: 10, farm_negative_window_width: 128, communications_link_control_word_reporting_period: 0 }.validate(), Err(ManagedParametersError::InvalidFarmNegativeWindowWidth));
    }
}
