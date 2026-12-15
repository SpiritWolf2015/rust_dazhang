//! 可靠 UDP 语义：按 sequence 去重、ACK 确认、确定性 tick 重传。
//!
//! 重传由**逻辑 tick** 驱动，不读墙钟（ADR 0002）；到达顺序不决定执行
//! 顺序，排序交给 [`crate::frame::FrameScheduler`]。ACK 为轻量控制包，
//! 不走可靠队列，避免无限递归。

use std::collections::{BTreeMap, BTreeSet};

use crate::error::NetError;
use crate::packet::{Packet, PacketKind, payload_ack};

struct Pending {
    bytes: Vec<u8>,
    sent_tick: u64,
}

/// 已发送但未确认的数据包队列。
pub struct ReliableSender {
    next_sequence: u32,
    unacked: BTreeMap<u32, Pending>,
    retransmit_after: u64,
}

impl ReliableSender {
    pub fn new(retransmit_after: u64) -> Self {
        Self {
            next_sequence: 1,
            unacked: BTreeMap::new(),
            retransmit_after: retransmit_after.max(1),
        }
    }

    /// 分配 sequence 并返回可直接发送的编码字节。
    pub fn queue(&mut self, mut packet: Packet) -> Result<(u32, Vec<u8>), NetError> {
        let sequence = self.next_sequence;
        self.next_sequence = self.next_sequence.wrapping_add(1);
        if self.next_sequence == 0 {
            self.next_sequence = 1;
        }
        packet.sequence = sequence;
        let bytes = packet.encode()?;
        self.unacked.insert(
            sequence,
            Pending {
                bytes: bytes.clone(),
                sent_tick: 0,
            },
        );
        Ok((sequence, bytes))
    }

    /// 确认一个 sequence；返回是否确实移除了未确认项。
    pub fn on_ack(&mut self, sequence: u32) -> bool {
        self.unacked.remove(&sequence).is_some()
    }

    /// 以确定性逻辑 tick 驱动重传；返回需重发的编码字节。
    pub fn tick(&mut self, tick: u64) -> Vec<Vec<u8>> {
        let mut retransmissions = Vec::new();
        for pending in self.unacked.values_mut() {
            if tick.saturating_sub(pending.sent_tick) >= self.retransmit_after {
                pending.sent_tick = tick;
                retransmissions.push(pending.bytes.clone());
            }
        }
        retransmissions
    }

    pub fn pending_count(&self) -> usize {
        self.unacked.len()
    }

    pub fn next_sequence(&self) -> u32 {
        self.next_sequence
    }
}

/// 接收侧去重集合；重复包也回 ACK，用于修复丢失的 ACK。
#[derive(Default)]
pub struct ReliableReceiver {
    delivered: BTreeSet<u32>,
}

impl ReliableReceiver {
    pub fn new() -> Self {
        Self::default()
    }

    /// 返回 `(是否为新包, 应 ACK 的 sequence)`。
    pub fn accept(&mut self, sequence: u32) -> (bool, u32) {
        let is_new = self.delivered.insert(sequence);
        (is_new, sequence)
    }

    pub fn delivered_count(&self) -> usize {
        self.delivered.len()
    }
}

/// 构造一个 ACK 控制包（不进可靠队列）。
pub fn ack_packet(sender: u8, acked_sequence: u32, frame: u64) -> Packet {
    Packet::new(
        PacketKind::Ack,
        sender,
        acked_sequence,
        frame,
        payload_ack(acked_sequence),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::frame::{FrameScheduler, apply_frame};
    use crate::packet::{FrameCommands, decode_commands, encode_commands, parse_ack};
    use w3_core::{Command, CommandKind, Frame, MatchConfig, RtsMatch, SimFixed, StaticWorld};

    fn data_packet() -> Packet {
        Packet::new(PacketKind::Input, 1, 0, 4, vec![1, 2, 3])
    }

    #[test]
    fn queue_assigns_increasing_sequences_and_encodes() {
        let mut sender = ReliableSender::new(3);
        let (s1, b1) = sender.queue(data_packet()).unwrap();
        let (s2, b2) = sender.queue(data_packet()).unwrap();
        assert_eq!((s1, s2), (1, 2));
        assert_eq!(sender.next_sequence(), 3);
        assert_eq!(sender.pending_count(), 2);
        assert_eq!(Packet::decode(&b1).unwrap().sequence, s1);
        assert_eq!(Packet::decode(&b2).unwrap().sequence, s2);
    }

    #[test]
    fn ack_removes_pending_and_is_idempotent() {
        let mut sender = ReliableSender::new(3);
        let (sequence, _) = sender.queue(data_packet()).unwrap();
        assert!(sender.on_ack(sequence));
        assert!(!sender.on_ack(sequence));
        assert_eq!(sender.pending_count(), 0);
    }

    #[test]
    fn retransmission_is_driven_by_tick_not_wall_clock() {
        let mut sender = ReliableSender::new(3);
        sender.queue(data_packet()).unwrap();
        assert!(sender.tick(1).is_empty());
        assert!(sender.tick(2).is_empty());
        let first = sender.tick(3);
        assert_eq!(first.len(), 1, "should retransmit once at threshold");
        assert!(
            sender.tick(4).is_empty(),
            "should not immediately retransmit again"
        );
        assert_eq!(sender.tick(6).len(), 1);
        sender.on_ack(1);
        assert!(
            sender.tick(9).is_empty(),
            "should stop retransmitting after ack"
        );
    }

    #[test]
    fn receiver_deduplicates_but_still_acks_duplicates() {
        let mut receiver = ReliableReceiver::new();
        assert_eq!(receiver.accept(7), (true, 7));
        assert_eq!(receiver.accept(7), (false, 7));
        assert_eq!(receiver.accept(9), (true, 9));
        assert_eq!(receiver.delivered_count(), 2);
        let ack = ack_packet(2, 7, 4);
        assert_eq!(parse_ack(&ack.payload).unwrap(), 7);
        assert_eq!(ack.kind, PacketKind::Ack);
    }

    fn frame_payload(frame: u64) -> Vec<u8> {
        let command = Command::new(Frame::new(frame), 1, frame as u32 + 1, CommandKind::Noop);
        encode_commands(&[command], &[]).unwrap()
    }

    fn decode_frame(bytes: &[u8]) -> FrameCommands {
        let packet = Packet::decode(bytes).unwrap();
        let (commands, gameplay) = decode_commands(&packet.payload).unwrap();
        FrameCommands {
            frame: packet.frame,
            commands,
            gameplay,
        }
    }

    fn new_match() -> RtsMatch {
        RtsMatch::create_with_world(
            MatchConfig::default(),
            StaticWorld::open_world(8, 8, SimFixed::from_int(4).unwrap()),
        )
    }

    /// 1.4 / 有序 UDP 与缺口重传：丢包由逻辑 tick 重传补齐、乱序按帧号
    /// 排序、等同重传幂等，缺口补发不改变帧序与逐帧哈希。
    #[test]
    fn gap_retransmission_preserves_integer_frame_order() {
        let mut sender = ReliableSender::new(2);
        let mut receiver = ReliableReceiver::new();
        let mut scheduler = FrameScheduler::new(0, 4);
        let mut encoded = Vec::new();
        for frame in 0..4u64 {
            let packet = Packet::new(PacketKind::Frame, 0, 0, frame, frame_payload(frame));
            encoded.push(sender.queue(packet).unwrap().1);
        }
        // 乱序投递：帧 1 首次发送丢弃，其余按 3 / 2 / 0 到达。
        for &index in &[3usize, 2, 0] {
            let packet = Packet::decode(&encoded[index]).unwrap();
            let (is_new, sequence) = receiver.accept(packet.sequence);
            assert!(is_new);
            assert_eq!(sequence, packet.sequence);
            scheduler.offer([decode_frame(&encoded[index])]);
        }
        // 帧 0 是连续首帧可放行，帧 1 缺口阻塞后续帧。
        let head = scheduler.take_ready().expect("frame zero is contiguous");
        assert_eq!(head.frame, 0);
        assert!(scheduler.take_ready().is_none(), "gap must block release");
        assert_eq!(scheduler.buffered_frames(), vec![2, 3]);

        // 逻辑 tick 驱动重传（不读墙钟）补齐缺口。
        let retransmissions = sender.tick(2);
        assert_eq!(retransmissions.len(), 4);
        let recovered = Packet::decode(&retransmissions[1]).unwrap();
        assert_eq!(recovered.frame, 1);
        let (is_new, _) = receiver.accept(recovered.sequence);
        assert!(is_new, "dropped frame recovered by tick retransmission");
        let (duplicate, _) = receiver.accept(recovered.sequence);
        assert!(!duplicate, "equal retransmission must be idempotent");
        let replay = decode_frame(&retransmissions[1]);
        scheduler.offer([replay.clone()]);

        let mut pending = vec![head];
        while let Some(frame) = scheduler.take_ready() {
            pending.push(frame);
        }
        let mut frames = Vec::new();
        let mut a = new_match();
        let mut b = new_match();
        for frame in pending {
            frames.push(frame.frame);
            let hash_a = apply_frame(&mut a, &frame.commands, &frame.gameplay).unwrap();
            let hash_b = apply_frame(&mut b, &frame.commands, &frame.gameplay).unwrap();
            assert_eq!(hash_a, hash_b);
            assert_eq!(a.first_difference(&b), None);
            scheduler.commit_applied(frame.frame).unwrap();
        }
        assert_eq!(frames, (0..4).collect::<Vec<_>>());
        assert_eq!(a.read_view().tick, 4, "exactly one step per frame");
        // 缺口补齐后再补发同一帧不重复执行、不改帧序。
        scheduler.offer([replay]);
        assert!(scheduler.take_ready().is_none(), "replay must not repeat");
        assert_eq!(scheduler.next_frame(), 4);

        // 元断言：按到达顺序释放的反例不连续，判据非恒真。
        let arrival = vec![3u64, 2, 0, 1];
        assert_ne!(arrival, frames, "criterion must detect arrival ordering");
        assert_eq!(frames, (0..4).collect::<Vec<_>>());
    }
}
