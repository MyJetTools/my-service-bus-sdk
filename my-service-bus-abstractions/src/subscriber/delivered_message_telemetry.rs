use my_telemetry::{EventDurationTracker, MyTelemetryContext};
use rust_extensions::StrOrString;

use crate::{MessageId, SbMessageHeaders};

pub struct DeliveredMessageTelemetry {
    telemetry_event_name: Option<String>,
    ctx: MyTelemetryContext,
    pub event_duration_tracker: Option<EventDurationTracker>,
    pub ignore_this_event: bool,
    pub message_id: MessageId,
}

impl DeliveredMessageTelemetry {
    pub fn new(
        topic_id: &str,
        queue_id: &str,
        message_id: MessageId,
        headers: &SbMessageHeaders,
    ) -> Self {
        use crate::{MY_TELEMETRY_HEADER, MY_TELEMETRY_PROCESS_NO_HEADER};
        let telemetry_event_name = format!("Handling event {}/{}", topic_id, queue_id,);

        // Before engage_telemetry starts the handling event: start_event_tracking takes its
        // number then, and it has to come after the publisher's
        if let Some(process_no) = headers.get(MY_TELEMETRY_PROCESS_NO_HEADER) {
            MyTelemetryContext::go_on_from_process_no_header(process_no);
        }

        if let Some(telemetry_value) = headers.get(MY_TELEMETRY_HEADER) {
            if let Ok(ctx) = MyTelemetryContext::parse_from_string(telemetry_value) {
                return Self {
                    ctx,
                    event_duration_tracker: None,
                    ignore_this_event: false,
                    message_id,
                    telemetry_event_name: Some(telemetry_event_name),
                }
                .into();
            }
        }

        Self::create_brand_new_telemetry(message_id, telemetry_event_name)
    }

    fn create_brand_new_telemetry(message_id: MessageId, telemetry_event_name: String) -> Self {
        Self {
            telemetry_event_name: Some(telemetry_event_name),
            ctx: MyTelemetryContext::create_empty(),
            event_duration_tracker: None,
            ignore_this_event: true,

            message_id,
        }
    }

    pub fn ignore_this_event(&mut self) {
        self.ignore_this_event = true;
    }

    pub fn enabled_duration_tracking_on_confirmation(&mut self) {
        if !self.ignore_this_event {
            if let Some(event_duration_tracker) = &mut self.event_duration_tracker {
                event_duration_tracker.do_not_ignore_this_event();
            }
        }
    }

    pub fn engage_telemetry(&mut self) -> MyTelemetryContext {
        if self.event_duration_tracker.is_none() {
            if let Some(telemetry_event_name) = self.telemetry_event_name.take() {
                let mut event_duration_tracker =
                    self.ctx.start_event_tracking(telemetry_event_name).add_tag(
                        "msg_id".to_string(),
                        self.message_id.get_value().to_string(),
                    );

                event_duration_tracker.ignore_this_event();

                self.event_duration_tracker = Some(event_duration_tracker);
            }
        }

        self.ctx.clone()
    }

    pub fn add_tag(
        &mut self,
        key: impl Into<StrOrString<'static>>,
        value: impl Into<StrOrString<'static>>,
    ) {
        match self.event_duration_tracker.take() {
            Some(event_duration_tracker) => {
                self.event_duration_tracker = Some(event_duration_tracker.add_tag(key, value));
            }
            None => {
                panic!("Telemetry is not engaged. Please call engage_telemetry before adding tags")
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{MY_TELEMETRY_HEADER, MY_TELEMETRY_PROCESS_NO_HEADER};

    // The counters are of the whole test process: ids no other test uses
    const PUBLISHER_PROCESS: i64 = 1_700_000_000_000_601;
    const NO_HEADER_PROCESS: i64 = 1_700_000_000_000_602;

    fn handling_event_number(telemetry: &mut DeliveredMessageTelemetry, process_id: i64) -> u64 {
        telemetry.engage_telemetry();

        telemetry
            .event_duration_tracker
            .as_ref()
            .expect("engage_telemetry starts the handling event")
            .numbers
            .get(process_id)
    }

    #[test]
    fn the_handling_event_comes_after_the_numbers_of_the_message() {
        let headers = SbMessageHeaders::new()
            .add(MY_TELEMETRY_HEADER, PUBLISHER_PROCESS.to_string())
            .add(
                MY_TELEMETRY_PROCESS_NO_HEADER,
                format!("{}:7", PUBLISHER_PROCESS),
            );

        let mut telemetry =
            DeliveredMessageTelemetry::new("topic", "queue", MessageId::new(1), &headers);

        assert_eq!(8, handling_event_number(&mut telemetry, PUBLISHER_PROCESS));

        // The handling event is started once
        telemetry.engage_telemetry();
        assert_eq!(
            Some(format!("{}:8", PUBLISHER_PROCESS)),
            MyTelemetryContext::Single(PUBLISHER_PROCESS).get_process_no_header()
        );
    }

    #[test]
    fn a_message_with_no_process_no_header_numbers_its_process_from_1() {
        let headers =
            SbMessageHeaders::new().add(MY_TELEMETRY_HEADER, NO_HEADER_PROCESS.to_string());

        let mut telemetry =
            DeliveredMessageTelemetry::new("topic", "queue", MessageId::new(1), &headers);

        assert_eq!(1, handling_event_number(&mut telemetry, NO_HEADER_PROCESS));
    }
}
