// rules.rs
#[macro_export]
macro_rules! id {
    ($id:expr) => {
        fn id(&self) -> u32 {
            $id
        }
    };
}

#[macro_export]
macro_rules! serialize {
    ($($field:ident),*) => {
        fn serialize(&self, w: &mut PacketWriter) {
            $(w.serialize(&self.$field);)*
        }
    };
}

#[macro_export]
macro_rules! deserialize {
    ($($field:ident),*) => {
        fn deserialize(&mut self, r: &mut PacketReader) {
            $(self.$field = r.deserialize();)*
        }
    };
}

#[macro_export]
macro_rules! as_any {
    () => {
        fn as_any(&self) -> &dyn std::any::Any {
            self
        }
    };
}

// 一体化宏，更简洁的用法
#[macro_export]
macro_rules! packet_impl {
    ($struct_name:ident, $id:expr, [$($field:ident),*]) => {
        impl Packet for $struct_name {
            crate::id!($id);
            
            fn serialize(&self, w: &mut PacketWriter) {
                $(w.serialize(&self.$field);)*
            }

            fn deserialize(&mut self, r: &mut PacketReader) {
                $(self.$field = r.deserialize();)*
            }
            
            fn as_any(&self) -> &dyn std::any::Any {
                self
            }
        }
    };
}
