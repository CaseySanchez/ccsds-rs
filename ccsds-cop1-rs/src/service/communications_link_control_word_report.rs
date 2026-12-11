/// CCSDS 232.1-B-2 - 6.3.2.4 CLCW
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommunicationsLinkControlWordReport {
    pub lockout_flag: bool,
    pub wait_flag: bool,
    pub retransmit_flag: bool,
    pub farm_b_counter: u8,
    pub report_value: u8,
}

#[cfg(test)]
mod test {
    use crate::service::communications_link_control_word_report::CommunicationsLinkControlWordReport;

    #[test]
    fn compares_communications_link_control_word_reports() {
        let communications_link_control_word_report = CommunicationsLinkControlWordReport {
            lockout_flag: false,
            wait_flag: true,
            retransmit_flag: false,
            farm_b_counter: 1,
            report_value: 2,
        };

        assert_eq!(communications_link_control_word_report, CommunicationsLinkControlWordReport { wait_flag: true, ..communications_link_control_word_report });
        assert_ne!(communications_link_control_word_report, CommunicationsLinkControlWordReport { lockout_flag: true, ..communications_link_control_word_report });
    }
}
