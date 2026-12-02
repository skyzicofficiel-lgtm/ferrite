//! FLEX pager support.

use crate::data::{Event, Src};

pub fn flex_event(e: &Event) -> bool {
    e.src == Src::Flex
}

impl App {
    pub fn flex_hit(
        &mut self,
        capcode: u32,
        baud: u16,
        text: &[u8],
    ) -> Event {
        let mut head = ferrite_ui::text::Buf::<20>::new();
        let _ = ufmt::uwrite!(head, "FLEX {}", capcode);

        self.notify_decode(head.as_bytes(), text);

        Event {
            src: Src::Flex,
            ago_s: 0,
            freq: 0,
            slot: 0,
            unread: true,
            id: capcode,
            x: baud,
            y: 0,
            pos: None,
            name: ferrite_ui::text::Buf::new(),
            text: ferrite_ui::text::Buf::from(text),
        }
    }
}
        src: Src::Flex,
        ago_s: 0,
        freq: 0,
        slot: 0,
        unread: true,
        id: capcode,
        x: baud,
        y: 0,
        pos: None,
        name: ferrite_ui::text::Buf::new(),
        text: ferrite_ui::text::Buf::from(text),
    }
}
