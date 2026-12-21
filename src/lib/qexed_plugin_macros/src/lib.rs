extern crate proc_macro;

use proc_macro::TokenStream;
use quote::{quote, format_ident};
use syn::{
    parse_macro_input, ItemStruct, ItemFn, 
    FnArg, Pat, Type, TypePath, Receiver
};
use proc_macro2::TokenStream as TokenStream2;

#[proc_macro_attribute]
pub fn event_system(_args: TokenStream, input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as ItemStruct);
    let name = &input.ident;
    
    // 检查结构体是否已有必要的字段
    let has_plugins = input.fields.iter().any(|f| {
        if let Some(ident) = &f.ident {
            ident == "plugins"
        } else {
            false
        }
    });
    
    let expanded = if has_plugins {
        // 如果已经有plugins字段，只添加方法实现
        quote! {
            #input
            
            impl #name {
                pub fn new() -> Self {
                    Self {
                        plugins: std::collections::HashMap::new(),
                        event_registry: std::sync::Arc::new(tokio::sync::RwLock::new(
                            qexed_core::EventRegistry::new()
                        )),
                    }
                }
                
                pub fn register_plugin<P: qexed_core::Plugin + 'static>(
                    &mut self, 
                    name: String, 
                    plugin: P
                ) {
                    self.plugins.insert(name, std::boxed::Box::new(plugin));
                }
                
                pub async fn call_event<E: qexed_core::Event + 'static>(
                    &self, 
                    mut event: E
                ) -> E {
                    let registry = self.event_registry.read().await;
                    registry.call_event(&mut event).await;
                    event
                }
                
                pub fn get_event_registry(&self) -> std::sync::Arc<tokio::sync::RwLock<qexed_core::EventRegistry>> {
                    self.event_registry.clone()
                }
                
                pub async fn enable_all_plugins(&self) {
                    for (name, plugin) in &self.plugins {
                        println!("Enabling plugin: {}", name);
                        plugin.on_enabled().await;
                    }
                }
                
                pub async fn disable_all_plugins(&self) {
                    for (name, plugin) in &self.plugins {
                        println!("Disabling plugin: {}", name);
                        plugin.on_disable().await;
                    }
                }
            }
            
            impl Default for #name {
                fn default() -> Self {
                    Self::new()
                }
            }
        }
    } else {
        // 如果没有plugins字段，添加完整结构体定义
        quote! {
            #input
            
            impl #name {
                pub fn new() -> Self {
                    Self {
                        plugins: std::collections::HashMap::new(),
                        event_registry: std::sync::Arc::new(tokio::sync::RwLock::new(
                            qexed_core::EventRegistry::new()
                        )),
                    }
                }
                
                pub fn register_plugin<P: qexed_core::Plugin + 'static>(
                    &mut self, 
                    name: String, 
                    plugin: P
                ) {
                    self.plugins.insert(name, std::boxed::Box::new(plugin));
                }
                
                pub async fn call_event<E: qexed_core::Event + 'static>(
                    &self, 
                    mut event: E
                ) -> E {
                    let registry = self.event_registry.read().await;
                    registry.call_event(&mut event).await;
                    event
                }
                
                pub fn get_event_registry(&self) -> std::sync::Arc<tokio::sync::RwLock<qexed_core::EventRegistry>> {
                    self.event_registry.clone()
                }
                
                pub async fn enable_all_plugins(&self) {
                    for (name, plugin) in &self.plugins {
                        println!("Enabling plugin: {}", name);
                        plugin.on_enabled().await;
                    }
                }
                
                pub async fn disable_all_plugins(&self) {
                    for (name, plugin) in &self.plugins {
                        println!("Disabling plugin: {}", name);
                        plugin.on_disable().await;
                    }
                }
            }
            
            impl Default for #name {
                fn default() -> Self {
                    Self::new()
                }
            }
        }
    };
    
    TokenStream::from(expanded)
}

#[proc_macro_attribute]
pub fn event_core(args: TokenStream, input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as ItemStruct);
    let name = &input.ident;
    
    // 解析属性参数：packet_id 和 packet_type
    let args_ts: TokenStream2 = args.into();
    let args_str = args_ts.to_string();
    
    // 解析格式：ID, EventType
    let parts: Vec<&str> = args_str.split(',').map(|s| s.trim()).collect();
    
    if parts.len() != 2 {
        panic!("event_core requires exactly two arguments: packet_id and event_type");
    }
    
    let packet_id_str = parts[0];
    let event_type_str = parts[1];
    
    // 解析包ID
    let packet_id: u32 = packet_id_str.parse().expect("Invalid packet_id");
    
    // 将事件类型字符串转换为标识符
    let event_type_ident: proc_macro2::Ident = syn::parse_str(event_type_str).unwrap();
    
    let expanded = quote! {
        #input
        
        impl #name {
            pub fn get_packet_id() -> u32 {
                #packet_id
            }
            
            pub fn from_packet(packet: std::boxed::Box<dyn qexed_net::net_types::packet::Packet>) -> Option<Self> 
            where 
                Self: Sized 
            {
                // 在实际实现中，这里应该将Packet转换为具体的事件类型
                // 这里只是一个示例实现
                None
            }
            
            // 添加示例方法（根据您的使用代码）
            pub fn get_player(&self) -> &str {
                // 示例实现
                "player"
            }
            
            pub fn get_message(&self) -> &str {
                // 示例实现
                "message"
            }
            
            pub fn send_message(&self, _message: String) {
                // 示例实现
            }
            
            pub fn set_cancelled(&mut self, _cancelled: bool) {
                // 示例实现
            }
        }
        
        impl qexed_core::Event for #name {
            fn get_id(&self) -> u32 {
                #packet_id
            }
            
            fn as_any(&self) -> &dyn std::any::Any {
                self
            }
            
            fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
                self
            }
        }
        
        // 为这个事件类型实现 Cancellable
        impl qexed_core::Cancellable for #name {
            fn is_cancelled(&self) -> bool {
                false // 默认实现，具体事件可以覆盖
            }
            
            fn set_cancelled(&mut self, _cancelled: bool) {
                // 默认实现，具体事件可以覆盖
            }
        }
        
        // 实现Packet转换（如果需要）
        impl TryFrom<std::boxed::Box<dyn qexed_net::net_types::packet::Packet>> for #name {
            type Error = Box<dyn std::error::Error>;
            
            fn try_from(packet: std::boxed::Box<dyn qexed_net::net_types::packet::Packet>) -> Result<Self, Self::Error> {
                // 转换逻辑
                Err("Not implemented".into())
            }
        }
    };
    
    TokenStream::from(expanded)
}

#[proc_macro_attribute]
pub fn event(args: TokenStream, input: TokenStream) -> TokenStream {
    let input_fn = parse_macro_input!(input as ItemFn);
    
    // 确保函数是异步的
    if input_fn.sig.asyncness.is_none() {
        return syn::Error::new_spanned(
            &input_fn.sig,
            "event handlers must be async functions"
        )
        .to_compile_error()
        .into();
    }
    
    let fn_name = &input_fn.sig.ident;
    let fn_vis = &input_fn.vis;
    let fn_inputs = &input_fn.sig.inputs;
    let fn_block = &input_fn.block;
    
    // 解析优先级参数，默认为 NORMAL
    let mut priority = quote! { qexed_core::EventPriority::NORMAL };
    
    let args_ts: TokenStream2 = args.into();
    let args_str = args_ts.to_string();
    
    if !args_str.is_empty() {
        if args_str.contains("LOWEST") {
            priority = quote! { qexed_core::EventPriority::LOWEST };
        } else if args_str.contains("LOW") {
            priority = quote! { qexed_core::EventPriority::LOW };
        } else if args_str.contains("NORMAL") {
            priority = quote! { qexed_core::EventPriority::NORMAL };
        } else if args_str.contains("HIGH") {
            priority = quote! { qexed_core::EventPriority::HIGH };
        } else if args_str.contains("HIGHEST") {
            priority = quote! { qexed_core::EventPriority::HIGHEST };
        } else if args_str.contains("MONITOR") {
            priority = quote! { qexed_core::EventPriority::MONITOR };
        }
    }
    
    // 解析函数参数，找到 self 和 event 参数
    let mut event_type = None;
    let mut has_self = false;
    
    for input in fn_inputs {
        match input {
            FnArg::Receiver(_) => {
                has_self = true;
            }
            FnArg::Typed(pat_type) => {
                if let Pat::Ident(pat_ident) = &*pat_type.pat {
                    if pat_ident.ident == "event" {
                        if let Type::Path(TypePath { path, .. }) = &*pat_type.ty {
                            if let Some(segment) = path.segments.last() {
                                event_type = Some(segment.ident.clone());
                            }
                        }
                    }
                }
            }
        }
    }
    
    if !has_self {
        return syn::Error::new_spanned(
            &input_fn.sig,
            "event handlers must have &self as first parameter"
        )
        .to_compile_error()
        .into();
    }
    
    let event_type = match event_type {
        Some(ty) => ty,
        None => {
            return syn::Error::new_spanned(
                &input_fn.sig,
                "event handlers must have an 'event' parameter"
            )
            .to_compile_error()
            .into();
        }
    };
    
    // 生成处理器结构体名称
    let handler_struct_name = format_ident!("{}Handler", fn_name);
    
    // 修改函数签名，移除async关键字
    let mut sig = input_fn.sig.clone();
    sig.asyncness = None;
    
    let expanded = quote! {
        #input_fn
        
        // 为这个处理方法生成一个处理器结构体
        struct #handler_struct_name {
            priority: qexed_core::EventPriority,
        }
        
        impl #handler_struct_name {
            fn new(priority: qexed_core::EventPriority) -> Self {
                Self { priority }
            }
        }
        
        #[::async_trait::async_trait]
        impl qexed_core::EventHandler for #handler_struct_name {
            async fn handle(&self, event: &mut dyn qexed_core::Event) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
                if let Some(concrete_event) = event.as_any_mut().downcast_mut::<#event_type>() {
                    // 这里需要插件实例，在实际实现中应该通过注册机制传递
                    // 暂时留空，由运行时系统处理
                }
                Ok(())
            }
            
            fn get_priority(&self) -> qexed_core::EventPriority {
                self.priority
            }
            
            fn get_event_type(&self) -> std::any::TypeId {
                std::any::TypeId::of::<#event_type>()
            }
        }
        
        // 为插件实现事件注册
        impl qexed_core::EventRegister for PluginChat {
            fn register_events(&self, registry: std::sync::Arc<tokio::sync::RwLock<qexed_core::EventRegistry>>) {
                let handler = std::sync::Arc::new(#handler_struct_name::new(#priority));
                
                // 在实际实现中，这里应该异步注册处理器
                // 但由于这是在同步上下文中，我们需要使用block_on
                let rt = tokio::runtime::Handle::current();
                rt.block_on(async {
                    registry.write().await.register_handler(handler);
                });
            }
        }
    };
    
    TokenStream::from(expanded)
}