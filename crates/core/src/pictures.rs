//! Which pictures a book still uses.

use crate::{AssetId, Book};
use serde::{Serialize, de::value::Error, ser::*};
use std::collections::BTreeSet;

impl Book {
    /// Drops the pictures that nothing in the book shows any more: no text, page, note, sheet,
    /// map, cover or snapshot, the trash included. Only for a book that was just opened, because
    /// the undo history does not know about it.
    pub(crate) fn drop_unused_pictures(&mut self) {
        let assets = std::mem::take(&mut self.assets);
        let used = used(self);
        self.assets =
            assets.into_iter().filter(|(id, _)| used.as_ref().is_none_or(|u| u.contains(id))).collect();
    }
}

/// `None` if something could not be searched: then nothing may be thrown away.
fn used(what: &impl Serialize) -> Option<BTreeSet<AssetId>> {
    let mut finder = Finder::default();
    what.serialize(&mut finder).ok()?;
    Some(finder.found)
}

/// Goes through everything that is written to a file and collects each [`AssetId`], known by its
/// type. So a new place for a picture is found without a line here.
#[derive(Default)]
struct Finder {
    found: BTreeSet<AssetId>,
    /// The next number is the one of a picture.
    picture: bool,
}

/// Values without a picture inside.
macro_rules! nothing {
    ($($name:ident($($kind:ty),*))*) => {
        $(fn $name(self, $(_: $kind),*) -> Result<(), Error> { Ok(()) })*
    };
}
/// Values that hold others: they are searched one by one.
macro_rules! group {
    ($($name:ident($($kind:ty),*) -> $group:ident)*) => {
        $(type $group = Self;
        fn $name(self, $(_: $kind),*) -> Result<Self, Error> { Ok(self) })*
    };
}

impl Serializer for &mut Finder {
    type Ok = ();
    type Error = Error;

    fn serialize_u64(self, n: u64) -> Result<(), Error> {
        if std::mem::take(&mut self.picture) {
            self.found.insert(AssetId(n));
        }
        Ok(())
    }
    fn serialize_newtype_struct<T: Serialize + ?Sized>(
        self,
        name: &'static str,
        inner: &T,
    ) -> Result<(), Error> {
        self.picture = name == "AssetId";
        inner.serialize(self)
    }
    fn serialize_newtype_variant<T: Serialize + ?Sized>(
        self,
        _: &'static str,
        _: u32,
        _: &'static str,
        inner: &T,
    ) -> Result<(), Error> {
        inner.serialize(self)
    }
    fn serialize_some<T: Serialize + ?Sized>(self, inner: &T) -> Result<(), Error> {
        inner.serialize(self)
    }
    nothing! {
        serialize_bool(bool) serialize_i8(i8) serialize_i16(i16) serialize_i32(i32) serialize_i64(i64)
        serialize_u8(u8) serialize_u16(u16) serialize_u32(u32) serialize_f32(f32) serialize_f64(f64)
        serialize_char(char) serialize_str(&str) serialize_bytes(&[u8]) serialize_none() serialize_unit()
        serialize_unit_struct(&'static str) serialize_unit_variant(&'static str, u32, &'static str)
    }
    group! {
        serialize_seq(Option<usize>) -> SerializeSeq
        serialize_tuple(usize) -> SerializeTuple
        serialize_tuple_struct(&'static str, usize) -> SerializeTupleStruct
        serialize_tuple_variant(&'static str, u32, &'static str, usize) -> SerializeTupleVariant
        serialize_map(Option<usize>) -> SerializeMap
        serialize_struct(&'static str, usize) -> SerializeStruct
        serialize_struct_variant(&'static str, u32, &'static str, usize) -> SerializeStructVariant
    }
}

/// How the parts of each kind of group arrive; `&'static str` is the name of a field.
macro_rules! parts {
    ($($group:ident { $($part:ident($($name:ty)?))* })*) => {$(
        impl $group for &mut Finder {
            type Ok = ();
            type Error = Error;
            $(fn $part<T: Serialize + ?Sized>(&mut self, $(_: $name,)? part: &T) -> Result<(), Error> {
                part.serialize(&mut **self)
            })*
            fn end(self) -> Result<(), Error> { Ok(()) }
        }
    )*};
}
parts! {
    SerializeSeq { serialize_element() }
    SerializeTuple { serialize_element() }
    SerializeTupleStruct { serialize_field() }
    SerializeTupleVariant { serialize_field() }
    SerializeMap { serialize_key() serialize_value() }
    SerializeStruct { serialize_field(&'static str) }
    SerializeStructVariant { serialize_field(&'static str) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::*;
    use std::{collections::BTreeMap, sync::Arc};

    fn picture(b: &mut Book) -> AssetId {
        b.add_asset("Ev.png", "image/png", [1].into())
    }
    fn shown(id: AssetId) -> Text {
        vec![Para::plain("Önce"), Para::of(ParaKind::Image(id), "")].into()
    }

    /// Every place of today, each with a picture of its own.
    #[test]
    fn a_picture_that_is_used_anywhere_stays() {
        let mut b = Book::new("Kış", "", Language::Turkish);
        let (first, chapter, scene) = (b.first(), b.children(b.first())[0], b.scenes()[0]);
        let second = b.add_volume(1, "Yaz");
        let gone = b.add_volume(2, "Çöp");
        let deleted = b.add_node(chapter, 1, NodeKind::Scene, "").unwrap();
        let sheet = b.add_sheet(SheetKind::Place, "Ev");
        use TextRef::*;
        let mut texts = vec![Scene(scene), Scene(deleted), Sheet(sheet)];
        texts.extend([first, chapter, scene].map(Notes));
        for v in [first, second, gone] {
            texts.extend([Copyright(v), Dedication(v), Epigraph(v), Acknowledgements(v), AboutAuthor(v)]);
        }
        let mut used = vec![];
        for at in texts {
            used.push(picture(&mut b));
            *b.text_mut(at).unwrap() = shown(*used.last().unwrap());
        }
        let mut one = || {
            used.push(picture(&mut b));
            *used.last().unwrap()
        };
        let (cover, trashed, face, map, old) = (one(), one(), one(), one(), one());
        b.volume_mut(second).info.cover = Some(cover);
        b.volume_mut(gone).info.cover = Some(trashed);
        b.sheet_mut(sheet).unwrap().image = Some(face);
        b.maps.push(StoryMap {
            id: MapId(900),
            name: String::new(),
            image: map,
            pins: vec![],
            pieces: vec![],
            water: Default::default(),
        });
        let scenes = vec![(NodeId(999), String::new(), shown(old))];
        let kept = Snapshot { id: SnapshotId(901), name: String::new(), created: String::new(), scenes };
        b.snapshots.push(Arc::new(kept));
        b.trash_node(deleted);
        b.trash_node(gone);

        let before = b.clone();
        b.drop_unused_pictures();
        assert!(b == before, "a picture in use was dropped");

        // The same numbers elsewhere are no pictures.
        let unused = picture(&mut b);
        b.node_mut(scene).word_goal = Some(unused.0 as u32);
        b.node_mut(scene).labels.insert(LabelId(unused.0));
        b.drop_unused_pictures();
        assert_eq!(b.assets.into_keys().collect::<Vec<_>>(), used);
    }

    /// A place that is invented one day.
    #[test]
    fn a_picture_is_found_wherever_it_is_put() {
        #[derive(Serialize)]
        enum Place {
            Pair(u8, AssetId),
            Named { page: Option<AssetId> },
            Empty,
        }
        #[derive(Serialize)]
        struct Unit;
        #[derive(Serialize)]
        struct Both(AssetId, Unit);
        #[derive(Serialize)]
        struct New {
            shelf: BTreeMap<String, Vec<Place>>,
            names: BTreeMap<AssetId, &'static str>,
            #[serde(flatten)]
            more: BTreeMap<&'static str, Both>,
        }
        let places = vec![Place::Pair(9, AssetId(1)), Place::Named { page: Some(AssetId(2)) }, Place::Empty];
        let new = New {
            shelf: [("a".into(), places)].into(),
            names: [(AssetId(3), "b")].into(),
            more: [("c", Both(AssetId(4), Unit))].into(),
        };
        assert_eq!(used(&new).unwrap(), [1, 2, 3, 4].map(AssetId).into());
    }
}
