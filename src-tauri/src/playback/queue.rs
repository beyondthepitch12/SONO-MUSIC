//! The playback queue.
//!
//! Pure data: an ordered list plus the index of the track that is loaded. No
//! audio, no database, no clock. Every transition the UI can trigger is a method
//! here, which is what makes queue behaviour testable without a sound card.

use super::{PlayableTrack, PlaybackError};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Queue {
    items: Vec<PlayableTrack>,
    current: Option<usize>,
}

/// What happened to the current track when one was removed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Removal {
    pub removed_current: bool,
}

impl Queue {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn items(&self) -> &[PlayableTrack] {
        &self.items
    }

    pub fn current_index(&self) -> Option<usize> {
        self.current
    }

    pub fn current(&self) -> Option<&PlayableTrack> {
        self.current.and_then(|index| self.items.get(index))
    }

    /// Replaces the queue and selects `start_index`. Used by "play this track"
    /// and "play this list from here".
    pub fn replace(
        &mut self,
        items: Vec<PlayableTrack>,
        start_index: usize,
    ) -> Result<(), PlaybackError> {
        if items.is_empty() {
            return Err(PlaybackError::new(
                super::codes::INVALID_QUEUE_INDEX,
                "There is nothing to play.",
            ));
        }
        if start_index >= items.len() {
            return Err(PlaybackError::invalid_queue_index());
        }
        self.items = items;
        self.current = Some(start_index);
        Ok(())
    }

    /// Appends tracks. Returns the index of the first appended track, or `None`
    /// when the batch was empty. The current selection is never changed.
    pub fn enqueue(&mut self, items: Vec<PlayableTrack>) -> Option<usize> {
        if items.is_empty() {
            return None;
        }
        let first = self.items.len();
        self.items.extend(items);
        Some(first)
    }

    pub fn clear(&mut self) {
        self.items.clear();
        self.current = None;
    }

    pub fn set_current(&mut self, index: usize) -> Result<(), PlaybackError> {
        if index >= self.items.len() {
            return Err(PlaybackError::invalid_queue_index());
        }
        self.current = Some(index);
        Ok(())
    }

    /// The track after the current one. With no selection, the first track is
    /// next, so a queue filled before pressing play still starts at the top.
    pub fn next_index(&self) -> Option<usize> {
        match self.current {
            Some(current) => {
                let next = current + 1;
                (next < self.items.len()).then_some(next)
            }
            None => (!self.items.is_empty()).then_some(0),
        }
    }

    pub fn previous_index(&self) -> Option<usize> {
        self.current.and_then(|current| current.checked_sub(1))
    }

    /// Removes one entry. Removing the current track clears the selection: the
    /// engine stops the output rather than silently starting something else.
    pub fn remove(&mut self, index: usize) -> Result<Removal, PlaybackError> {
        if index >= self.items.len() {
            return Err(PlaybackError::invalid_queue_index());
        }

        self.items.remove(index);

        let mut removed_current = false;
        self.current = match self.current {
            Some(current) if current == index => {
                removed_current = true;
                None
            }
            Some(current) if current > index => Some(current - 1),
            other => other,
        };

        if self.items.is_empty() {
            self.current = None;
        }

        Ok(Removal { removed_current })
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::time::Duration;

    use super::*;

    fn track(id: &str) -> PlayableTrack {
        PlayableTrack {
            id: id.to_string(),
            path: PathBuf::from(format!("/music/{id}.mp3")),
            title: id.to_string(),
            artist_name: None,
            album_title: None,
            duration_hint: Some(Duration::from_secs(60)),
            has_artwork: false,
            artwork_mime: None,
        }
    }

    fn ids(queue: &Queue) -> Vec<&str> {
        queue
            .items()
            .iter()
            .map(|track| track.id.as_str())
            .collect()
    }

    #[test]
    fn enqueue_keeps_order_and_does_not_select_anything() {
        let mut queue = Queue::new();
        assert_eq!(queue.enqueue(vec![track("a"), track("b")]), Some(0));
        assert_eq!(queue.enqueue(vec![track("c")]), Some(2));
        assert_eq!(ids(&queue), ["a", "b", "c"]);
        assert_eq!(queue.current_index(), None);
    }

    #[test]
    fn enqueue_of_nothing_reports_no_index() {
        let mut queue = Queue::new();
        assert_eq!(queue.enqueue(Vec::new()), None);
        assert!(queue.items().is_empty());
    }

    #[test]
    fn replace_selects_the_requested_start_and_rejects_bad_input() {
        let mut queue = Queue::new();
        queue
            .replace(vec![track("a"), track("b"), track("c")], 1)
            .expect("replace");
        assert_eq!(queue.current_index(), Some(1));
        assert_eq!(queue.current().map(|t| t.id.as_str()), Some("b"));

        assert_eq!(
            queue.replace(vec![track("a")], 1).unwrap_err().code,
            super::super::codes::INVALID_QUEUE_INDEX
        );
        assert_eq!(
            queue.replace(Vec::new(), 0).unwrap_err().code,
            super::super::codes::INVALID_QUEUE_INDEX
        );
    }

    #[test]
    fn next_and_previous_walk_the_queue_and_stop_at_the_edges() {
        let mut queue = Queue::new();
        queue
            .replace(vec![track("a"), track("b")], 0)
            .expect("replace");

        assert_eq!(queue.next_index(), Some(1));
        assert_eq!(queue.previous_index(), None);

        queue.set_current(1).expect("set current");
        assert_eq!(queue.next_index(), None);
        assert_eq!(queue.previous_index(), Some(0));
    }

    #[test]
    fn next_without_a_selection_starts_at_the_top() {
        let mut queue = Queue::new();
        assert_eq!(queue.next_index(), None);
        queue.enqueue(vec![track("a")]);
        assert_eq!(queue.next_index(), Some(0));
    }

    #[test]
    fn removing_an_earlier_track_shifts_the_selection() {
        let mut queue = Queue::new();
        queue
            .replace(vec![track("a"), track("b"), track("c")], 2)
            .expect("replace");

        let removal = queue.remove(0).expect("remove");
        assert!(!removal.removed_current);
        assert_eq!(queue.current_index(), Some(1));
        assert_eq!(queue.current().map(|t| t.id.as_str()), Some("c"));
        assert_eq!(ids(&queue), ["b", "c"]);
    }

    #[test]
    fn removing_a_later_track_keeps_the_selection() {
        let mut queue = Queue::new();
        queue
            .replace(vec![track("a"), track("b"), track("c")], 1)
            .expect("replace");

        let removal = queue.remove(2).expect("remove");
        assert!(!removal.removed_current);
        assert_eq!(queue.current_index(), Some(1));
        assert_eq!(ids(&queue), ["a", "b"]);
    }

    #[test]
    fn removing_the_current_track_clears_the_selection() {
        let mut queue = Queue::new();
        queue
            .replace(vec![track("a"), track("b"), track("c")], 1)
            .expect("replace");

        let removal = queue.remove(1).expect("remove");
        assert!(removal.removed_current);
        assert_eq!(queue.current_index(), None);
        assert_eq!(ids(&queue), ["a", "c"]);
    }

    #[test]
    fn removing_out_of_range_is_an_error_and_changes_nothing() {
        let mut queue = Queue::new();
        queue.replace(vec![track("a")], 0).expect("replace");

        assert_eq!(
            queue.remove(4).unwrap_err().code,
            super::super::codes::INVALID_QUEUE_INDEX
        );
        assert_eq!(ids(&queue), ["a"]);
        assert_eq!(queue.current_index(), Some(0));
    }

    #[test]
    fn clearing_empties_the_queue_and_the_selection() {
        let mut queue = Queue::new();
        queue
            .replace(vec![track("a"), track("b")], 0)
            .expect("replace");
        queue.clear();
        assert!(queue.items().is_empty());
        assert_eq!(queue.current_index(), None);
    }
}
