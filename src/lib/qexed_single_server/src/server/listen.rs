use std::sync::Arc;
use tokio::sync::Mutex;

impl super::Server {
    pub async fn listen(self:Arc<Self>) -> anyhow::Result<()> {

        let server = Arc::clone(&self);
        while let std::result::Result::Ok((socket, socketaddr)) = server.tcplistener.accept().await
        {
            let server = Arc::clone(&server);
            // 原始数据包收发通过(2进制版)
            let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
            let (rs, ws) = tokio::io::split(socket);

            let packet_socket =
                qexed_net::PacketListener::new(rs, ws, server.network_compression_threshold);
            let (pk_send, pk_listen) = tokio::sync::mpsc::unbounded_channel();

            // 客户端网络读写分离
            let (mut packet_read, packet_write) = packet_socket.split();
            let packet_write_raw: Arc<Mutex<qexed_net::PacketSend>> =
                Arc::new(Mutex::new(packet_write));
            let packet_write_listen = Arc::clone(&packet_write_raw);
            let packet_write_event = Arc::clone(&packet_write_raw);
            let pk_send2 = pk_send.clone(); // 克隆用于第二个任务
            let server1 = Arc::clone(&server);
            let server2 = Arc::clone(&server);
            // API:Send 数据包接口
            // 数据包层(处理初始数据包)
            // 我们的 packet_write 并没有使用锁,packet_listen 使用 packet_write 的情况只有在初始连接阶段使用
            tokio::spawn(async move {
                let _ = server1
                    .packet_listen(
                        rx,
                        pk_send.clone(),
                        Arc::clone(&packet_write_listen),
                        socketaddr.clone(),
                    )
                    .await;
            });
            // 网络层,维持网络连接和连接状态的层
            tokio::spawn(async move {
                loop {
                    let raw_packets = packet_read.read().await;
                    // log::info!("{:?}",raw_packets);
                    if raw_packets.is_err() {
                        let _ = tx.send(vec![]);
                        drop(tx);
                        return;
                    }
                    let packets = raw_packets.unwrap();
                    
                    let _ = tx.send(packets);
                }
            });
            // 数据包处理函数
            // 我们的 packet_write 并没有使用锁,packet_listen 使用 packet_write 的情况只有在初始连接阶段使用
            // 但是在这个阶段有部分例外
            // 游戏进行前,纯查询类型的我们会在这里使用。
            tokio::spawn(async move {
                let _ = server2
                    .packet_event(
                        pk_listen,
                        pk_send2.clone(),
                        Arc::clone(&packet_write_event),
                        socketaddr.clone(),
                    )
                    .await;
            });
        }
        Ok(())
    }
    pub fn run_services(&mut self)->anyhow::Result<()>{
        self.services.run()?;
        Ok(())
    }
}
