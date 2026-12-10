use my_telemetry::MyTelemetryContext;

use crate::SbMessageHeaders;

pub fn apply_publish_telemetry(headers: &mut SbMessageHeaders, my_telemetry: &MyTelemetryContext) {
    headers.add_header(
        crate::MY_TELEMETRY_HEADER.to_string(),
        my_telemetry.as_string(),
    );

    // A message is one-way: nothing comes back, so the events of the publisher after it may
    // share numbers with the subscriber's
    if let Some(process_no) = my_telemetry.get_process_no_header() {
        headers.add_header(crate::MY_TELEMETRY_PROCESS_NO_HEADER, process_no);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_process_no_header_is_the_same_as_my_telemetry_one() {
        assert_eq!(
            my_telemetry::PROCESS_NO_HEADER,
            crate::MY_TELEMETRY_PROCESS_NO_HEADER
        );
    }

    #[test]
    fn the_last_numbers_of_the_process_go_with_the_message() {
        // The counters are of the whole test process: an id no other test uses
        const PROCESS: i64 = 1_700_000_000_000_501;

        let ctx = MyTelemetryContext::Single(PROCESS);
        ctx.take_event_numbers();
        ctx.take_event_numbers();

        let mut headers = SbMessageHeaders::new();
        apply_publish_telemetry(&mut headers, &ctx);

        assert_eq!(
            Some(PROCESS.to_string().as_str()),
            headers.get(crate::MY_TELEMETRY_HEADER)
        );
        assert_eq!(
            Some(format!("{}:2", PROCESS).as_str()),
            headers.get(crate::MY_TELEMETRY_PROCESS_NO_HEADER)
        );
    }

    #[test]
    fn a_process_with_no_numbers_sends_no_process_no_header() {
        const PROCESS: i64 = 1_700_000_000_000_502;

        let mut headers = SbMessageHeaders::new();
        apply_publish_telemetry(&mut headers, &MyTelemetryContext::Single(PROCESS));

        assert_eq!(
            Some(PROCESS.to_string().as_str()),
            headers.get(crate::MY_TELEMETRY_HEADER)
        );
        assert_eq!(None, headers.get(crate::MY_TELEMETRY_PROCESS_NO_HEADER));
        assert_eq!(1, headers.len());
    }
}
