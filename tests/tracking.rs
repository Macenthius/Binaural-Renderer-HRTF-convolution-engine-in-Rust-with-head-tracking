//! Head tracking and the command line.

use binaural_renderer::cli::{Command, HrtfChoice, Options, TrackerKind};
use binaural_renderer::math::Quat;
use binaural_renderer::tracking::{
    HeadFilter, HeadTracker, ManualHead, OpenTrackReceiver, SweepingHead, parse_packet,
};
use std::net::UdpSocket;
use std::time::{Duration, Instant};

fn packet(yaw: f64, pitch: f64, roll: f64) -> Vec<u8> {
    [1.0, 2.0, 3.0, yaw, pitch, roll]
        .iter()
        .flat_map(|v: &f64| v.to_le_bytes())
        .collect()
}

fn assert_angles(q: Quat, expected: (f64, f64, f64)) {
    let (yaw, pitch, roll) = q.to_yaw_pitch_roll();
    for (a, b) in [(yaw, expected.0), (pitch, expected.1), (roll, expected.2)] {
        assert!(
            (a - b).abs() < 1e-6,
            "{:?} is not {expected:?}",
            (yaw, pitch, roll)
        );
    }
}

#[test]
fn packets_are_checked() {
    assert_eq!(
        parse_packet(&packet(10.0, -5.0, 2.0)),
        Some([10.0, -5.0, 2.0])
    );
    assert_eq!(parse_packet(&[]), None);
    assert_eq!(parse_packet(&packet(1.0, 1.0, 1.0)[..47]), None);
    assert_eq!(parse_packet(&[0; 49]), None);
    for bad in [f64::NAN, f64::INFINITY, 1e9] {
        assert_eq!(parse_packet(&packet(0.0, bad, 0.0)), None);
    }
}

/// Polls until `count` packets have arrived, returning the last orientation.
fn wait_for(receiver: &mut OpenTrackReceiver, count: u64) -> Option<Quat> {
    let start = Instant::now();
    let mut newest = None;
    loop {
        newest = receiver.poll(0.0).or(newest);
        let (accepted, rejected) = receiver.packet_counts();
        if accepted + rejected >= count {
            return newest;
        }
        assert!(start.elapsed() < Duration::from_secs(5), "packets got lost");
        std::thread::sleep(Duration::from_millis(1));
    }
}

#[test]
fn receives_real_packets() {
    let mut receiver = OpenTrackReceiver::bind("127.0.0.1:0", [false; 3]).unwrap();
    let sender = UdpSocket::bind("127.0.0.1:0").unwrap();
    let address = receiver.address().unwrap();
    assert!(receiver.poll(0.0).is_none(), "polling must not wait");

    // Only the newest matters.
    for yaw in [5.0, 10.0, 25.0] {
        sender.send_to(&packet(yaw, 4.0, -3.0), address).unwrap();
    }
    assert_angles(wait_for(&mut receiver, 3).unwrap(), (25.0, 4.0, -3.0));

    // Broken packets are counted and ignored, whatever their size.
    let broken: [&[u8]; 3] = [&[1; 10], &[0; 1000], &packet(f64::NAN, 0.0, 0.0)];
    for bytes in broken {
        sender.send_to(bytes, address).unwrap();
    }
    assert!(wait_for(&mut receiver, 6).is_none());
    assert_eq!(receiver.packet_counts(), (3, 3));

    // It still works afterwards.
    sender.send_to(&packet(-8.0, 0.0, 0.0), address).unwrap();
    assert_angles(wait_for(&mut receiver, 7).unwrap(), (-8.0, 0.0, 0.0));
}

#[test]
fn axes_can_be_reversed() {
    let mut receiver = OpenTrackReceiver::bind("127.0.0.1:0", [true, false, true]).unwrap();
    let sender = UdpSocket::bind("127.0.0.1:0").unwrap();
    let address = receiver.address().unwrap();
    sender.send_to(&packet(20.0, 10.0, 5.0), address).unwrap();
    assert_angles(wait_for(&mut receiver, 1).unwrap(), (-20.0, 10.0, -5.0));
}

fn yaw(degrees: f64) -> Quat {
    Quat::from_yaw_pitch_roll(degrees, 0.0, 0.0)
}

#[test]
fn smoothing_covers_63_percent_in_one_time_constant() {
    let mut filter = HeadFilter::new(0.040);
    let mut head = Quat::IDENTITY;
    for _ in 0..8 {
        head = filter.update(Some(yaw(50.0)), 0.005);
    }
    let expected = 50.0 * (1.0 - (-1.0f64).exp());
    assert!((head.to_yaw_pitch_roll().0 - expected).abs() < 0.01);

    let mut direct = HeadFilter::new(0.0);
    assert_angles(direct.update(Some(yaw(50.0)), 0.005), (50.0, 0.0, 0.0));
}

#[test]
fn a_lost_tracker_leaves_the_head_where_it_was() {
    let mut filter = HeadFilter::new(0.040);
    filter.update(Some(yaw(30.0)), 1.0);
    let mut head = Quat::IDENTITY;
    for _ in 0..1000 {
        head = filter.update(None, 0.005);
    }
    assert_angles(head, (30.0, 0.0, 0.0));
}

#[test]
fn recentring_makes_the_current_direction_forward() {
    let mut filter = HeadFilter::new(0.0);
    let tilted = Quat::from_yaw_pitch_roll(20.0, -12.0, 3.0);
    filter.update(Some(tilted), 0.005);
    filter.recentre();
    assert_angles(filter.update(None, 0.005), (0.0, 0.0, 0.0));
    let next = filter.update(Some(tilted * yaw(15.0)), 0.005);
    assert_angles(next, (15.0, 0.0, 0.0));
}

#[test]
fn heads_without_a_camera() {
    let mut sweep = SweepingHead {
        angle: 60.0,
        period: 4.0,
    };
    assert_angles(sweep.poll(1.0).unwrap(), (60.0, 0.0, 0.0));
    assert_angles(sweep.poll(3.0).unwrap(), (-60.0, 0.0, 0.0));

    let mut manual = ManualHead::default();
    manual.turn(170.0, 80.0);
    manual.turn(20.0, -50.0);
    assert_angles(manual.poll(0.0).unwrap(), (-170.0, 30.0, 0.0));
}

fn parse(line: &str) -> Result<Options, String> {
    Options::parse(line.split_whitespace().map(str::to_owned))
}

#[test]
fn command_line_is_understood() {
    let options = parse(
        "live --tracker opentrack --port 5000 --invert yaw,roll --gain -6 \
         --hrtf ears.sofa --source a@b.wav@-30,10,2 --source c.wav@0,0,1",
    )
    .unwrap();
    assert_eq!(options.command, Command::Live);
    assert_eq!(options.tracker, TrackerKind::OpenTrack);
    assert_eq!(options.port, 5000);
    assert_eq!(options.invert, [true, false, true]);
    assert_eq!(options.gain_db, -6.0);
    assert_eq!(options.hrtf, HrtfChoice::File("ears.sofa".into()));
    assert_eq!(options.sources.len(), 2);
    let first = &options.sources[0];
    assert_eq!(first.file.to_str(), Some("a@b.wav"));
    assert_eq!(
        (first.azimuth, first.elevation, first.distance),
        (-30.0, 10.0, 2.0)
    );
    assert!(options.bind.is_loopback(), "must be private by default");
    assert_eq!(parse("").unwrap().command, Command::Help);
}

#[test]
fn command_line_mistakes_are_reported() {
    for line in [
        "dance",
        "live --port",
        "live --port 99999",
        "live --gain loud",
        "live --gain NaN",
        "live --gain 60",
        "live --invert sideways",
        "live --source a.wav",
        "live --source a.wav@1,2",
        "live --source a.wav@1,2,-3",
        "live --source a.wav@1,2,inf",
        "render --rate 0",
        "render --colour red",
    ] {
        assert!(parse(line).is_err(), "accepted {line:?}");
    }
}
