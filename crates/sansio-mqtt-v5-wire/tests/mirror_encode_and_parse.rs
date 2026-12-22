//! Adapted from <https://github.com/mqttjs/mqtt-packet/blob/e39fb28c10628720fb50e5eb355492684ff0caaa/test.js>
//!
//! Note that some tests were not spec complaint, so they were adapted.
//!
//! The original tests are distributed under the following license:
//!
//! The MIT License (MIT)
//!
//! Copyright (c) 2014-2017 mqtt-packet contributors, listed at
//! <https://github.com/mqttjs/mqtt-packet#contributors>
//!
//! Permission is hereby granted, free of charge, to any person obtaining a copy
//! of this software and associated documentation files (the "Software"), to
//! deal in the Software without restriction, including without limitation the
//! rights to use, copy, modify, merge, publish, distribute, sublicense, and/or
//! sell copies of the Software, and to permit persons to whom the Software is
//! furnished to do so, subject to the following conditions:
//!
//! The above copyright notice and this permission notice shall be included in
//! all copies or substantial portions of the Software.
//!
//! THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
//! IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
//! FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
//! AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
//! LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
//! FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS
//! IN THE SOFTWARE.

use core::num::NonZero;
use encode::Encodable as _;
use encode::EncodableSize as _;
use sansio_mqtt_v5_wire::*;
use winnow::Parser as _;
use winnow::error::ContextError;

#[rstest::fixture]
fn settings() -> ParserSettings {
    ParserSettings::default()
}

#[test]
fn remaining_types_have_expected_clone_and_eq_shape() {
    fn assert_clone_eq<T: Clone + Eq>() {}

    assert_clone_eq::<PingReq>();

    let packet = PingReq {};
    let cloned = packet.clone();
    assert_eq!(packet, cloned);
}

#[rstest::rstest]
#[case(vec! [16, 255, 255, 255, 255])]
#[case(vec! [16, 255, 255, 255, 128])]
#[case(vec! [16, 255, 255, 255, 255, 1])]
#[case(vec! [16, 255, 255, 255, 255, 127])]
#[case(vec! [16, 255, 255, 255, 255, 128])]
#[case(vec! [16, 255, 255, 255, 255, 255, 1])]
fn assert_that_parsing_fails_with_invalid_variable_byte_integers(
    settings: ParserSettings,
    #[case] input: Vec<u8>,
) {
    ControlPacket::parser::<_, ContextError, ContextError>(&settings)
        .parse(&input[..])
        .unwrap_err();
}

#[rstest::rstest]
#[case::protocol_id(vec! [16, 4, 0, 6, 77, 81])]
#[case::missing_protocol_version(vec! [
    16, 8, // Header
    0, 6, // Protocol ID length
    77, 81, 73, 115, 100, 112, // Protocol ID
])]
#[case::missing_keep_alive(vec! [
    16, 10, // Header
    0, 6, // Protocol ID length
    77, 81, 73, 115, 100, 112, // Protocol ID
    3,   // Protocol version
    246, // Connect flags
])]
#[case::missing_client_id(vec! [
    16, 10, // Header
    0, 6, // Protocol ID length
    77, 81, 73, 115, 100, 112, // Protocol ID
    3,   // Protocol version
    246, // Connect flags
    0, 30, // Keepalive
])]
#[case::missing_will_topic(vec! [
    16, 16, // Header
    0, 6, // Protocol ID length
    77, 81, 73, 115, 100, 112, // Protocol ID
    3,   // Protocol version
    246, // Connect flags
    0, 30, // Keepalive
    0, 2, // Will topic length
    0, 0, // Will topic
])]
#[case::missing_will_payload(vec! [
    16, 23, // Header
    0, 6, // Protocol ID length
    77, 81, 73, 115, 100, 112, // Protocol ID
    3,   // Protocol version
    246, // Connect flags
    0, 30, // Keepalive
    0, 5, // Will topic length
    116, 111, 112, 105, 99, // Will topic
    0, 2, // Will payload length
    0, 0, // Will payload
])]
#[case::invalid_username(vec! [
    16, 32, // Header
    0, 6, // Protocol ID length
    77, 81, 73, 115, 100, 112, // Protocol ID
    3,   // Protocol version
    246, // Connect flags
    0, 30, // Keepalive
    0, 5, // Will topic length
    116, 111, 112, 105, 99, // Will topic
    0, 7, // Will payload length
    112, 97, 121, 108, 111, 97, 100, // Will payload
    0, 2, // Username length
    0, 0, // Username
])]
#[case::missing_password(
    vec! [
        16, 42, // Header
        0, 6, // Protocol ID length
        77, 81, 73, 115, 100, 112, // Protocol ID
        3,   // Protocol version
        246, // Connect flags
        0, 30, // Keepalive
        0, 5, // Will topic length
        116, 111, 112, 105, 99, // Will topic
        0, 7, // Will payload length
        112, 97, 121, 108, 111, 97, 100, // Will payload
        0, 8, // Username length
        117, 115, 101, 114, 110, 97, 109, 101, // Username
        0, 2, // Password length
        0, 0, // Password
    ]
)]
#[case::header_flags_bits(
    vec! [
        18, 10, // Header
        0, 4, // Protocol ID length
        0x4d, 0x51, 0x54, 0x54, // Protocol ID
        3,    // Protocol version
        2,    // Connect flags
        0, 30, // Keepalive
    ]
)]
#[case::flag_bit_0_must_be_0(
    vec! [
        16, 10, // Header
        0, 4, // Protocol ID length
        0x4d, 0x51, 0x54, 0x54, // Protocol ID
        3,    // Protocol version
        3,    // Connect flags
        0, 30, // Keepalive
    ]
)]
#[case::publish_will_retain_flag_must_be_zero_when_will_flag_is_zero(
    vec! [
        16, 10, // Header
        0, 4, // Protocol ID length
        0x4d, 0x51, 0x54, 0x54, // Protocol ID
        3,    // Protocol version
        0x22, // Connect flags
        0, 30, // Keepalive
    ]
)]
#[case::will_qos_must_be_zero_when_will_flag_is_zero(
    vec! [
        16, 10, // Header
        0, 4, // Protocol ID length
        0x4d, 0x51, 0x54, 0x54, // Protocol ID
        3,    // Protocol version
        0x12, // Connect flags
        0, 30, // Keepalive
    ]
)]
#[case::will_qos_must_be_zero_when_will_flag_is_set_to_zero(
    vec! [
        16, 10, // Header
        0, 4, // Protocol ID length
        0x4d, 0x51, 0x54, 0x54, // Protocol ID
        3,    // Protocol version
        0xa,  // Connect flags
        0, 30, // Keepalive
    ]
)]
#[case::packet_too_short(
    vec! [
        16, // Header
        8,  // Packet length
        0, 4, // Protocol ID length
        77, 81, 84, 84, // MQTT
        5,  // Version
        2,  // Clean Start enabled
        0, 0, // Keep-Alive
        0, // Property Length
        0, 0, // Properties
           // No payload
    ]
)]
fn assert_that_parsing_an_invalid_field_on_connect_fails(
    settings: ParserSettings,
    #[case] input: Vec<u8>,
) {
    ControlPacket::parser::<_, ContextError, ContextError>(&settings)
        .parse(&input[..])
        .unwrap_err();
}

#[rstest::rstest]
#[case::flags_bits_7_1_must_be_set_to_0(
    vec! [
        32, 2, // header
        2, // flags
        5, // return code
    ]
)]
#[case::invalid_return_code(
    vec! [
        32, 2,    // header
        0,    // flags
        5, // return code as character
])]
#[case::invalid_header_flag_bits_must_be_0x0(
    vec! [
        33, 2, // header
        0, // flags
        5, // return code
    ]
)]
fn assert_that_parsing_an_invalid_field_on_connack_fails(
    settings: ParserSettings,
    #[case] input: Vec<u8>,
) {
    ControlPacket::parser::<_, ContextError, ContextError>(&settings)
        .parse(&input[..])
        .unwrap_err();
}

#[rstest::rstest]
#[case::no_payload(
    vec! [
        130, // Header
        0,   // Packet length
    ]
)]
fn assert_that_parsing_an_invalid_field_on_subscribe_fails(
    settings: ParserSettings,
    #[case] input: Vec<u8>,
) {
    ControlPacket::parser::<_, ContextError, ContextError>(&settings)
        .parse(&input[..])
        .unwrap_err();
}

#[rstest::rstest]
#[case::no_payload(
    vec! [
        144, // Header
        0,   // Packet length
    ]
)]
fn assert_that_parsing_an_invalid_field_on_suback_fails(
    settings: ParserSettings,
    #[case] input: Vec<u8>,
) {
    ControlPacket::parser::<_, ContextError, ContextError>(&settings)
        .parse(&input[..])
        .unwrap_err();
}

#[rstest::rstest]
#[case::no_payload(
    vec! [
        162, // Header
        0,   // Packet length
    ]
)]
fn assert_that_parsing_an_invalid_field_on_unsubscribe_fails(
    settings: ParserSettings,
    #[case] input: Vec<u8>,
) {
    ControlPacket::parser::<_, ContextError, ContextError>(&settings)
        .parse(&input[..])
        .unwrap_err();
}

#[rstest::rstest]
#[case::no_payload(
    vec! [
        176, // Header
        0,   // Packet length
    ]
)]
#[case::no_properties(
    vec! [
        176, // Header
        1,   // Packet length
        1,
    ]
)]
fn assert_that_parsing_an_invalid_field_on_unsuback_fails(
    settings: ParserSettings,
    #[case] input: Vec<u8>,
) {
    ControlPacket::parser::<_, ContextError, ContextError>(&settings)
        .parse(&input[..])
        .unwrap_err();
}

#[rstest::rstest]
#[case::connect_mqtt5(
    vec! [
        16, 125, // Header
        0, 4, // Protocol ID length
        77, 81, 84, 84, // Protocol ID
        5,  // Protocol version
        54, // Connect flags
        0, 30, // Keepalive
        47, // properties length
        17, 0, 0, 4, 210, // sessionExpiryInterval
        33, 1, 176, // receiveMaximum
        39, 0, 0, 0, 100, // maximumPacketSize
        34, 1, 200, // topicAliasMaximum
        25, 1, // requestResponseInformation
        23, 1, // requestProblemInformation,
        38, 0, 4, 116, 101, 115, 116, 0, 4, 116, 101, 115, 116, // userProperties,
        21, 0, 4, 116, 101, 115, 116, // authenticationMethod
        22, 0, 4, 1, 2, 3, 4, // authenticationData
        0, 4, // Client ID length
        116, 101, 115, 116, // Client ID
        47,  // will properties
        24, 0, 0, 4, 210, // will delay interval
        1, 0, // payload format indicator
        2, 0, 0, 16, 225, // message expiry interval
        3, 0, 4, 116, 101, 115, 116, // content type
        8, 0, 5, 116, 111, 112, 105, 99, // response topic
        9, 0, 4, 1, 2, 3, 4, // correlation data
        38, 0, 4, 116, 101, 115, 116, 0, 4, 116, 101, 115, 116, // user properties
        0, 5, // Will topic length
        116, 111, 112, 105, 99, // Will topic
        0, 4, // Will payload length
        4, 3, 2, 1, // Will payload
    ],
    ControlPacket::Connect(
        Connect::builder()
            .protocol_name(Utf8String::try_new("MQTT").unwrap())
            .protocol_version(5)
            .clean_start(true)
            .client_identifier(Utf8String::try_new("test").unwrap())
            .maybe_keep_alive(NonZero::new(30))
            .will(
                Will::builder()
                    .topic(Topic::try_new("topic").unwrap())
                    .payload(BinaryData::try_new([4, 3, 2, 1].as_slice()).unwrap())
                    .qos(Qos::ExactlyOnce)
                    .retain(true)
                    .properties(
                        WillProperties::builder()
                            .will_delay_interval(1234)
                            .payload_format_indicator(FormatIndicator::Unspecified)
                            .message_expiry_interval(4321)
                            .content_type(Utf8String::try_new("test").unwrap())
                            .response_topic(Topic::try_new("topic").unwrap())
                            .maybe_correlation_data(BinaryData::try_from(&[1, 2, 3, 4]).ok())
                            .user_properties(vec![(
                                Utf8String::try_new("test").unwrap(),
                                Utf8String::try_new("test").unwrap(),
                            )])
                            .build(),
                    )
                    .build(),
            )
            .properties(
                ConnectProperties::builder()
                    .session_expiry_interval(1234)
                    .maybe_receive_maximum(NonZero::new(432))
                    .maybe_maximum_packet_size(NonZero::new(100))
                    .topic_alias_maximum(456)
                    .request_response_information(true)
                    .request_problem_information(true)
                    .authentication(AuthenticationKind::WithData {
                        method: Utf8String::try_new("test").unwrap(),
                        data: BinaryData::try_new([1, 2, 3, 4].as_slice()).unwrap(),
                    })
                    .user_properties(vec![(
                        Utf8String::try_new("test").unwrap(),
                        Utf8String::try_new("test").unwrap(),
                    )])
                    .build(),
            )
            .build(),
    )
)]
#[case::connect_mqtt_5_with_will_properties_but_with_empty_will_payload(
    vec! [
        16, 121, // Header
        0, 4, // Protocol ID length
        77, 81, 84, 84, // Protocol ID
        5,  // Protocol version
        54, // Connect flags
        0, 30, // Keepalive
        47, // properties length
        17, 0, 0, 4, 210, // sessionExpiryInterval
        33, 1, 176, // receiveMaximum
        39, 0, 0, 0, 100, // maximumPacketSize
        34, 1, 200, // topicAliasMaximum
        25, 1, // requestResponseInformation
        23, 1, // requestProblemInformation,
        38, 0, 4, 116, 101, 115, 116, 0, 4, 116, 101, 115, 116, // userProperties,
        21, 0, 4, 116, 101, 115, 116, // authenticationMethod
        22, 0, 4, 1, 2, 3, 4, // authenticationData
        0, 4, // Client ID length
        116, 101, 115, 116, // Client ID
        47,  // will properties
        24, 0, 0, 4, 210, // will delay interval
        1, 0, // payload format indicator
        2, 0, 0, 16, 225, // message expiry interval
        3, 0, 4, 116, 101, 115, 116, // content type
        8, 0, 5, 116, 111, 112, 105, 99, // response topic
        9, 0, 4, 1, 2, 3, 4, // correlation data
        38, 0, 4, 116, 101, 115, 116, 0, 4, 116, 101, 115, 116, // user properties
        0, 5, // Will topic length
        116, 111, 112, 105, 99, // Will topic
        0, 0, // Will payload length
    ],
    ControlPacket::Connect(
        Connect::builder()
            .protocol_name(Utf8String::try_new("MQTT").unwrap())
            .protocol_version(5)
            .clean_start(true)
            .client_identifier(Utf8String::try_new("test").unwrap())
            .maybe_keep_alive(NonZero::new(30))
            .will(
                Will::builder()
                    .topic(Topic::try_new("topic").unwrap())
                    .payload(BinaryData::default())
                    .qos(Qos::ExactlyOnce)
                    .retain(true)
                    .properties(
                        WillProperties::builder()
                            .will_delay_interval(1234)
                            .payload_format_indicator(FormatIndicator::Unspecified)
                            .message_expiry_interval(4321)
                            .content_type(Utf8String::try_new("test").unwrap())
                            .response_topic(Topic::try_new("topic").unwrap())
                            .maybe_correlation_data(BinaryData::try_from(&[1, 2, 3, 4]).ok())
                            .user_properties(vec![(
                                Utf8String::try_new("test").unwrap(),
                                Utf8String::try_new("test").unwrap(),
                            )])
                            .build(),
                    )
                    .build(),
            )
            .properties(
                ConnectProperties::builder()
                    .session_expiry_interval(1234)
                    .maybe_receive_maximum(NonZero::new(432))
                    .maybe_maximum_packet_size(NonZero::new(100))
                    .topic_alias_maximum(456)
                    .request_response_information(true)
                    .request_problem_information(true)
                    .authentication(AuthenticationKind::WithData {
                        method: Utf8String::try_new("test").unwrap(),
                        data: BinaryData::try_new([1, 2, 3, 4].as_slice()).unwrap(),
                    })
                    .user_properties(vec![(
                        Utf8String::try_new("test").unwrap(),
                        Utf8String::try_new("test").unwrap(),
                    )])
                    .build(),
            )
            .build(),
    )
)]
#[case::connect_mqtt_5_without_will_properties(
    vec! [
        16, 78, // Header
        0, 4, // Protocol ID length
        77, 81, 84, 84, // Protocol ID
        5,  // Protocol version
        54, // Connect flags
        0, 30, // Keepalive
        47, // properties length
        17, 0, 0, 4, 210, // sessionExpiryInterval
        33, 1, 176, // receiveMaximum
        39, 0, 0, 0, 100, // maximumPacketSize
        34, 1, 200, // topicAliasMaximum
        25, 1, // requestResponseInformation
        23, 1, // requestProblemInformation,
        38, 0, 4, 116, 101, 115, 116, 0, 4, 116, 101, 115, 116, // userProperties,
        21, 0, 4, 116, 101, 115, 116, // authenticationMethod
        22, 0, 4, 1, 2, 3, 4, // authenticationData
        0, 4, // Client ID length
        116, 101, 115, 116, // Client ID
        0,   // will properties
        0, 5, // Will topic length
        116, 111, 112, 105, 99, // Will topic
        0, 4, // Will payload length
        4, 3, 2, 1, // Will payload
    ],
    ControlPacket::Connect(
        Connect::builder()
            .protocol_name(Utf8String::try_new("MQTT").unwrap())
            .protocol_version(5)
            .clean_start(true)
            .client_identifier(Utf8String::try_new("test").unwrap())
            .maybe_keep_alive(NonZero::new(30))
            .will(
                Will::builder()
                    .topic(Topic::try_new("topic").unwrap())
                    .payload(BinaryData::try_new([4, 3, 2, 1].as_slice()).unwrap())
                    .qos(Qos::ExactlyOnce)
                    .retain(true)
                    .build(),
            )
            .properties(
                ConnectProperties::builder()
                    .session_expiry_interval(1234)
                    .maybe_receive_maximum(NonZero::new(432))
                    .maybe_maximum_packet_size(NonZero::new(100))
                    .topic_alias_maximum(456)
                    .request_response_information(true)
                    .request_problem_information(true)
                    .authentication(AuthenticationKind::WithData {
                        method: Utf8String::try_new("test").unwrap(),
                        data: BinaryData::try_new([1, 2, 3, 4].as_slice()).unwrap(),
                    })
                    .user_properties(vec![(
                        Utf8String::try_new("test").unwrap(),
                        Utf8String::try_new("test").unwrap(),
                    )])
                    .build(),
            )
            .build(),
    )
)]
#[case::no_clientid_with_5(
    vec! [
        16, 16, // Header
        0, 4, // Protocol ID length
        77, 81, 84, 84, // Protocol ID
        5, // Protocol version
        2, // Connect flags
        0, 60, // Keepalive
        3, // Property Length
        33, 0, 20, // receiveMaximum
        0, 0, // Client ID length
    ],
    ControlPacket::Connect(
        Connect::builder()
            .protocol_name(Utf8String::try_new("MQTT").unwrap())
            .protocol_version(5)
            .clean_start(true)
            .client_identifier(Utf8String::try_new("").unwrap())
            .maybe_keep_alive(NonZero::new(60))
            .properties(
                ConnectProperties::builder()
                    .maybe_receive_maximum(NonZero::new(20))
                    .build(),
            )
            .build(),
    )
)]
// Note: The original test was not MQTT5 compliant because the properties were missing.
#[case::utf8_clientid_with_5(
    vec! [
        16, 24, // Header
        0, 4, // Protocol ID length
        77, 81, 84, 84, // Protocol ID
        5,  // Protocol version
        2,  // Connect flags
        0, 30, // Keepalive
        0, // Property Length
        0, 11, // Client ID length
        197, 166, // Ŧ (UTF-8: 0xc5a6)
        196, 151, // ė (UTF-8: 0xc497)
        197, 155, // ś (utf-8: 0xc59b)
        116, // t (utf-8: 0x74)
        240, 159, 156, 132, // 🜄 (utf-8: 0xf09f9c84)
    ],
    ControlPacket::Connect(
        Connect::builder()
            .protocol_name(Utf8String::try_new("MQTT").unwrap())
            .protocol_version(5)
            .clean_start(true)
            .client_identifier(Utf8String::try_new("Ŧėśt🜄").unwrap())
            .maybe_keep_alive(NonZero::new(30))
            .build(),
    )
)]
#[case::version_5_conack(
    vec! [
        32, 3, // Fixed Header (CONNACK, Remaining Length)
        0, 140, // Variable Header (Session not present, Bad authentication method)
        0,   // Property Length Zero
    ],
    ControlPacket::ConnAck(
        ConnAck::builder()
            .kind(ConnAckKind::Other {
                reason_code: ConnackReasonCode::BadAuthenticationMethod,
            })
            .build(),
    )
)]
#[case::version_5_puback(
    vec! [
        64, 2, // Fixed Header (PUBACK, Remaining Length)
        0, 42, // Variable Header (Message ID)
    ],
    ControlPacket::PubAck(
        PubAck::builder()
            .packet_id(NonZero::new(42).unwrap())
            .reason_code(PubAckReasonCode::Success)
            .build(),
    )
)]
// Note: This test had a reason code of 0, which by itself is not valid.
#[case::version_5_puback_2_1(
    vec! [
        64, 2, // Fixed Header (PUBACK, Remaining Length)
        0, 42,
    ],
    ControlPacket::PubAck(
        PubAck::builder()
            .packet_id(NonZero::new(42).unwrap())
            .reason_code(PubAckReasonCode::Success)
            .build(),
    )
)]
#[case::version_5_puback_3(
    vec! [
        64, 4, // Fixed Header (PUBACK, Remaining Length)
        0, 42, 0, // Variable Header (2 Bytes: Packet Identifier 42, Reason code: 0 Success)
        0, // no properties
    ],
    ControlPacket::PubAck(
        PubAck::builder()
            .packet_id(NonZero::new(42).unwrap())
            .reason_code(PubAckReasonCode::Success)
            .build(),
    )
)]
// Note: The original test was not MQTT5 compliant because the properties and reason code were
// missing.
#[case::version_5_connack_1(
    vec! [
        32, 3, // Fixed Header (CONNACK, Remaining Length)
        1, // Variable Header. Session present set
        0, 0,
    ],
    ControlPacket::ConnAck(
        ConnAck::builder()
            .kind(ConnAckKind::ResumePreviousSession)
            .build(),
    )
)]
#[case::version_5_connack_3(
    vec! [
        32, 3, // Fixed Header (CONNACK, Remaining Length)
        1, 0, // Variable Header (Session Present: 1 => true, Implied Reason code: Success)
        0, // no properties
    ],
    ControlPacket::ConnAck(
        ConnAck::builder()
            .kind(ConnAckKind::ResumePreviousSession)
            .build(),
    )
)]
#[case::version_5_disconnect_1(
    vec! [
        224, 0, // Fixed Header (DISCONNECT, Remaining Length)
    ],
    ControlPacket::Disconnect(
        Disconnect::builder()
            .reason_code(DisconnectReasonCode::NormalDisconnection)
            .build(),
    )
)]
#[case::version_5_disconnect_2(
    vec! [
        224, 2, // Fixed Header (DISCONNECT, Remaining Length)
        0, // Variable Header (Reason code: 0 Success)
        0, // no properties
    ],
    ControlPacket::Disconnect(
        Disconnect::builder()
            .reason_code(DisconnectReasonCode::NormalDisconnection)
            .build(),
    )
)]
// Note: This test was invalid because the properties were missing.
#[case::connack_with_return_code_0(
    vec! [
        32, 3, // Fixed Header (CONNACK, Remaining Length)
        0, 0, // Variable Header (Session not present, Return code: 0 Success)
        0, // Property Length Zero
    ],
    ControlPacket::ConnAck(
        ConnAck::builder()
            .kind(ConnAckKind::Other {
                reason_code: ConnackReasonCode::Success,
            })
            .build(),
    )
)]
#[case::connack_mqtt_5_with_properties(
    vec! [
        32, 87, 0, 0, 84, // properties length
        17, 0, 0, 4, 210, // sessionExpiryInterval
        33, 1, 176, // receiveMaximum
        36, 1, // Maximum qos
        37, 1, // retainAvailable
        39, 0, 0, 0, 100, // maximumPacketSize
        18, 0, 4, 116, 101, 115, 116, // assignedClientIdentifier
        34, 1, 200, // topicAliasMaximum
        31, 0, 4, 116, 101, 115, 116, // reasonString
        38, 0, 4, 116, 101, 115, 116, 0, 4, 116, 101, 115, 116, // userProperties
        40, 1, // wildcardSubscriptionAvailable
        41, 1, // subscriptionIdentifiersAvailable
        42, 0, // sharedSubscriptionAvailable
        19, 4, 210, // serverKeepAlive
        26, 0, 4, 116, 101, 115, 116, // responseInformation
        28, 0, 4, 116, 101, 115, 116, // serverReference
        21, 0, 4, 116, 101, 115, 116, // authenticationMethod
        22, 0, 4, 1, 2, 3, 4, // authenticationData
    ],
    ControlPacket::ConnAck(
        ConnAck::builder()
            .kind(ConnAckKind::Other {
                reason_code: ConnackReasonCode::Success,
            })
            .properties(
                ConnAckProperties::builder()
                    .session_expiry_interval(1234)
                    .maybe_receive_maximum(NonZero::new(432))
                    .maximum_qos(MaximumQoS::AtLeastOnce)
                    .retain_available(true)
                    .maybe_maximum_packet_size(NonZero::new(100))
                    .assigned_client_identifier(Utf8String::try_new("test").unwrap())
                    .topic_alias_maximum(456)
                    .reason_string(Utf8String::try_new("test").unwrap())
                    .user_properties(vec![(
                        Utf8String::try_new("test").unwrap(),
                        Utf8String::try_new("test").unwrap(),
                    )])
                    .wildcard_subscription_available(true)
                    .subscription_identifiers_available(true)
                    .shared_subscription_available(false)
                    .server_keep_alive(1234)
                    .response_information(Utf8String::try_new("test").unwrap())
                    .server_reference(Utf8String::try_new("test").unwrap())
                    .authentication(AuthenticationKind::WithData {
                        method: Utf8String::try_new("test").unwrap(),
                        data: BinaryData::try_new([1, 2, 3, 4].as_slice()).unwrap(),
                    })
                    .build(),
            )
            .build(),
    )
)]
// Note: This test was modified as the maximum_qos value was not spec compliant
#[case::connack_mqtt_5_with_properties_and_doubled_user_properties(
    vec! [
        32, 100, 0, 0, 97, // properties length
        17, 0, 0, 4, 210, // sessionExpiryInterval
        33, 1, 176, // receiveMaximum
        36, 1, // Maximum qos
        37, 1, // retainAvailable
        39, 0, 0, 0, 100, // maximumPacketSize
        18, 0, 4, 116, 101, 115, 116, // assignedClientIdentifier
        34, 1, 200, // topicAliasMaximum
        31, 0, 4, 116, 101, 115, 116, // reasonString
        38, 0, 4, 116, 101, 115, 116, 0, 4, 116, 101, 115, 116, 38, 0, 4, 116, 101, 115, 116, 0, 4,
        116, 101, 115, 116, // userProperties
        40, 1, // wildcardSubscriptionAvailable
        41, 1, // subscriptionIdentifiersAvailable
        42, 0, // sharedSubscriptionAvailable
        19, 4, 210, // serverKeepAlive
        26, 0, 4, 116, 101, 115, 116, // responseInformation
        28, 0, 4, 116, 101, 115, 116, // serverReference
        21, 0, 4, 116, 101, 115, 116, // authenticationMethod
        22, 0, 4, 1, 2, 3, 4, // authenticationData
    ],
    ControlPacket::ConnAck(
        ConnAck::builder()
            .kind(ConnAckKind::Other {
                reason_code: ConnackReasonCode::Success,
            })
            .properties(
                ConnAckProperties::builder()
                    .session_expiry_interval(1234)
                    .maybe_receive_maximum(NonZero::new(432))
                    .maximum_qos(MaximumQoS::AtLeastOnce)
                    .retain_available(true)
                    .maybe_maximum_packet_size(NonZero::new(100))
                    .assigned_client_identifier(Utf8String::try_new("test").unwrap())
                    .topic_alias_maximum(456)
                    .reason_string(Utf8String::try_new("test").unwrap())
                    .user_properties(vec![
                        (Utf8String::try_new("test").unwrap(), Utf8String::try_new("test").unwrap()),
                        (Utf8String::try_new("test").unwrap(), Utf8String::try_new("test").unwrap()),
                    ])
                    .wildcard_subscription_available(true)
                    .subscription_identifiers_available(true)
                    .shared_subscription_available(false)
                    .server_keep_alive(1234)
                    .response_information(Utf8String::try_new("test").unwrap())
                    .server_reference(Utf8String::try_new("test").unwrap())
                    .authentication(AuthenticationKind::WithData {
                        method: Utf8String::try_new("test").unwrap(),
                        data: BinaryData::try_new([1, 2, 3, 4].as_slice()).unwrap(),
                    })
                    .build(),
            )
            .build(),
    )
)]
#[case::publish_mqtt_5_properties(
    vec! [
        61, 86, // Header
        0, 4, // Topic length
        116, 101, 115, 116, // Topic (test)
        0, 10, // Message ID
        73, // properties length
        1, 1, // payloadFormatIndicator
        2, 0, 0, 16, 225, // message expiry interval
        35, 0, 100, // topicAlias
        8, 0, 5, 116, 111, 112, 105, 99, // response topic
        9, 0, 4, 1, 2, 3, 4, // correlationData
        38, 0, 4, 116, 101, 115, 116, 0, 4, 116, 101, 115, 116, // userProperties
        38, 0, 4, 116, 101, 115, 116, 0, 4, 116, 101, 115, 116, // userProperties
        38, 0, 4, 116, 101, 115, 116, 0, 4, 116, 101, 115, 116, // userProperties
        11, 120, // subscriptionIdentifier
        3, 0, 4, 116, 101, 115, 116, // content type
        116, 101, 115, 116, // Payload (test)
    ],
    ControlPacket::Publish(
        Publish::builder()
            .kind(PublishKind::Repetible {
                packet_id: NonZero::new(10).unwrap(),
                qos: GuaranteedQoS::ExactlyOnce,
                dup: true,
            })
            .retain(true)
            .topic(Topic::try_new("test").unwrap())
            .payload(Payload::new([116, 101, 115, 116].as_slice()))
            .properties(
                PublishProperties::builder()
                    .payload_format_indicator(FormatIndicator::Utf8)
                    .message_expiry_interval(4321)
                    .maybe_topic_alias(NonZero::new(100))
                    .response_topic(Topic::try_new("topic").unwrap())
                    .maybe_correlation_data(BinaryData::try_from(&[1, 2, 3, 4]).ok())
                    .user_properties(vec![
                        (Utf8String::try_new("test").unwrap(), Utf8String::try_new("test").unwrap()),
                        (Utf8String::try_new("test").unwrap(), Utf8String::try_new("test").unwrap()),
                        (Utf8String::try_new("test").unwrap(), Utf8String::try_new("test").unwrap()),
                    ])
                    .subscription_identifiers(vec![NonZero::new(120).unwrap()])
                    .maybe_content_type(Utf8String::try_from("test").ok())
                    .build(),
            )
            .build(),
    )
)]
#[case::publish_with_multiple_subscription_identifiers(
    vec![
        61, 22, // Header: PUBLISH with dup=1, qos=ExactlyOnce, retain=1
        0, 4, // Topic length
        116, 101, 115, 116, // Topic ("test")
        0, 10, // Packet ID
        9,  // properties length
        1, 0, // PayloadFormatIndicator = Unspecified
        11, 1, // SubscriptionIdentifier = 1
        11, 255, 255, 255, 127, // SubscriptionIdentifier = 268_435_455 (VBI max)
        116, 101, 115, 116, // Payload ("test")
    ],
    ControlPacket::Publish(
        Publish::builder()
            .kind(PublishKind::Repetible {
                packet_id: NonZero::new(10).unwrap(),
                qos: GuaranteedQoS::ExactlyOnce,
                dup: true,
            })
            .retain(true)
            .topic(Topic::try_new("test").unwrap())
            .payload(Payload::new([116, 101, 115, 116].as_slice()))
            .properties(
                PublishProperties::builder()
                    .payload_format_indicator(FormatIndicator::Unspecified)
                    .subscription_identifiers(vec![
                        NonZero::new(1).unwrap(),
                        NonZero::new(268_435_455).unwrap(),
                    ])
                    .build(),
            )
            .build(),
    )
)]
fn assert_that_different_packets_can_be_decoded_and_encoded(
    settings: ParserSettings,
    #[case] encoded_packet_buffer: Vec<u8>,
    #[case] expected_packet: ControlPacket,
) {
    let decoded_packet = ControlPacket::parser::<_, ContextError, ContextError>(&settings)
        .parse(&*encoded_packet_buffer)
        .unwrap();
    assert_eq!(
        decoded_packet, expected_packet,
        "The decoded packet should be equal to the expected packet"
    );

    let mut encoded_packet_buffer = Vec::with_capacity(expected_packet.encoded_size().unwrap());
    expected_packet.encode(&mut encoded_packet_buffer).unwrap();
    let settings = ParserSettings::default();
    let re_decoded_packet = ControlPacket::parser::<_, ContextError, ContextError>(&settings)
        .parse(&encoded_packet_buffer[..])
        .unwrap();
    assert_eq!(
        re_decoded_packet, expected_packet,
        "The re-decoded packet should be equal to the expected packet"
    );
}

#[rstest::rstest]
#[case::user_name_some_password_none(
    ControlPacket::Connect(
        Connect::builder()
            .protocol_name(Utf8String::try_new("MQTT").unwrap())
            .protocol_version(5)
            .clean_start(true)
            .client_identifier(Utf8String::try_new("").unwrap())
            .user_name(Utf8String::try_new("alice").unwrap())
            .build(),
    )
)]
#[case::user_name_none_password_some(
    ControlPacket::Connect(
        Connect::builder()
            .protocol_name(Utf8String::try_new("MQTT").unwrap())
            .protocol_version(5)
            .clean_start(true)
            .client_identifier(Utf8String::try_new("").unwrap())
            .password(BinaryData::try_new(b"secret".as_slice()).unwrap())
            .build(),
    )
)]
#[case::user_name_some_password_some(
    ControlPacket::Connect(
        Connect::builder()
            .protocol_name(Utf8String::try_new("MQTT").unwrap())
            .protocol_version(5)
            .clean_start(true)
            .client_identifier(Utf8String::try_new("").unwrap())
            .user_name(Utf8String::try_new("alice").unwrap())
            .password(BinaryData::try_new(b"secret".as_slice()).unwrap())
            .build(),
    )
)]
fn assert_connect_user_name_and_password_roundtrip(
    settings: ParserSettings,
    #[case] packet: ControlPacket,
) {
    let mut buf = Vec::with_capacity(packet.encoded_size().unwrap());
    packet.encode(&mut buf).unwrap();
    let reparsed = ControlPacket::parser::<_, ContextError, ContextError>(&settings)
        .parse(&buf[..])
        .unwrap();
    assert_eq!(
        packet, reparsed,
        "CONNECT user_name/password round-trip failed"
    );
}
