use anyhow::{Result, anyhow};
use std::sync::Arc;
use std::sync::atomic::{AtomicI32, AtomicU64, Ordering};
use std::time::{Duration, Instant};
use tokio::sync::{Semaphore, mpsc, oneshot};

/// 高性能实体ID分配器
#[derive(Debug)]
pub struct EntityIdAllocator {
    /// 下一个可用的ID
    next_id: Arc<AtomicI32>,
    /// 已回收的ID池（使用无锁队列）
    recycled_ids: Arc<crossbeam::queue::SegQueue<i32>>,
    /// 活跃ID的位图（用于快速查询ID状态）
    active_ids: Arc<dashmap::DashSet<i32>>,
    /// 性能指标
    metrics: Arc<AllocatorMetrics>,
    /// 请求处理通道
    request_rx: mpsc::Receiver<AllocatorRequest>,
}

/// 分配器性能指标
#[derive(Debug)]
struct AllocatorMetrics {
    total_allocations: AtomicU64,
    total_recycles: AtomicU64,
    total_queries: AtomicU64,
    allocation_duration: AtomicU64,
    recycle_duration: AtomicU64,
    query_duration: AtomicU64,
}

/// 分配器请求
#[derive(Debug)]
pub enum AllocatorRequest {
    Allocate {
        response: oneshot::Sender<Result<i32>>,
    },
    Recycle {
        id: i32,
        response: oneshot::Sender<Result<bool>>,
    },
    Query {
        id: i32,
        response: oneshot::Sender<Result<bool>>,
    },
    BatchAllocate {
        count: usize,
        response: oneshot::Sender<Result<Vec<i32>>>,
    },
    BatchRecycle {
        ids: Vec<i32>,
        response: oneshot::Sender<Result<usize>>,
    },
    Shutdown,
}

impl EntityIdAllocator {
    pub fn new() -> (Self, AllocatorHandle) {
        let (request_tx, request_rx) = mpsc::channel(10000); // 增大通道容量

        let allocator = EntityIdAllocator {
            next_id: Arc::new(AtomicI32::new(1)),
            recycled_ids: Arc::new(crossbeam::queue::SegQueue::new()),
            active_ids: Arc::new(dashmap::DashSet::new()),
            metrics: Arc::new(AllocatorMetrics {
                total_allocations: AtomicU64::new(0),
                total_recycles: AtomicU64::new(0),
                total_queries: AtomicU64::new(0),
                allocation_duration: AtomicU64::new(0),
                recycle_duration: AtomicU64::new(0),
                query_duration: AtomicU64::new(0),
            }),
            request_rx,
        };

        let handle = AllocatorHandle {
            request_tx,
            metrics: allocator.metrics.clone(),
        };

        (allocator, handle)
    }

    /// 运行分配器主循环
    pub async fn run(mut self) -> Result<()> {
        log::info!("实体ID分配器启动");

        let mut shutdown = false;

        while !shutdown {
            match self.request_rx.recv().await {
                Some(request) => {
                    match request {
                        AllocatorRequest::Allocate { response } => {
                            let start = Instant::now();
                            let result = self.handle_allocate().await;
                            let duration = start.elapsed().as_micros() as u64;
                            self.metrics
                                .allocation_duration
                                .fetch_add(duration, Ordering::Relaxed);
                            self.metrics
                                .total_allocations
                                .fetch_add(1, Ordering::Relaxed);
                            let _ = response.send(result);
                        }
                        AllocatorRequest::Recycle { id, response } => {
                            let start = Instant::now();
                            let result = self.handle_recycle(id).await;
                            let duration = start.elapsed().as_micros() as u64;
                            self.metrics
                                .recycle_duration
                                .fetch_add(duration, Ordering::Relaxed);
                            self.metrics.total_recycles.fetch_add(1, Ordering::Relaxed);
                            let _ = response.send(result);
                        }
                        AllocatorRequest::Query { id, response } => {
                            let start = Instant::now();
                            let result = self.handle_query(id).await;
                            let duration = start.elapsed().as_micros() as u64;
                            self.metrics
                                .query_duration
                                .fetch_add(duration, Ordering::Relaxed);
                            self.metrics.total_queries.fetch_add(1, Ordering::Relaxed);
                            let _ = response.send(result);
                        }
                        AllocatorRequest::BatchAllocate { count, response } => {
                            let start = Instant::now();
                            let result = self.handle_batch_allocate(count).await;
                            let duration = start.elapsed().as_micros() as u64;
                            // 批量分配按单个操作计数，但时间累加
                            self.metrics
                                .allocation_duration
                                .fetch_add(duration, Ordering::Relaxed);
                            self.metrics
                                .total_allocations
                                .fetch_add(1, Ordering::Relaxed);
                            let _ = response.send(result);
                        }
                        AllocatorRequest::BatchRecycle { ids, response } => {
                            let start = Instant::now();
                            let result = self.handle_batch_recycle(ids).await;
                            let duration = start.elapsed().as_micros() as u64;
                            self.metrics
                                .recycle_duration
                                .fetch_add(duration, Ordering::Relaxed);
                            self.metrics.total_recycles.fetch_add(1, Ordering::Relaxed);
                            let _ = response.send(result);
                        }
                        AllocatorRequest::Shutdown => {
                            shutdown = true;
                        }
                    }
                }
                None => {
                    log::info!("实体ID分配器通道已关闭");
                    break;
                }
            }
        }

        log::info!("实体ID分配器已停止");
        Ok(())
    }

    async fn handle_allocate(&self) -> Result<i32> {
        // 优先使用回收的ID
        if let Some(recycled_id) = self.recycled_ids.pop() {
            // 确保回收的ID没有被错误地标记为活跃
            if !self.active_ids.contains(&recycled_id) {
                self.active_ids.insert(recycled_id);
                return Ok(recycled_id);
            }
        }

        // 分配新ID
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);

        // 检查ID是否溢出（避免负数）
        if id <= 0 || id == i32::MAX {
            return Err(anyhow!("ID分配器溢出，无法分配更多ID"));
        }

        self.active_ids.insert(id);
        Ok(id)
    }

    async fn handle_recycle(&self, id: i32) -> Result<bool> {
        if self.active_ids.remove(&id).is_some() {
            // 添加到回收池（无锁操作）
            self.recycled_ids.push(id);
            Ok(true)
        } else {
            Ok(false)
        }
    }

    async fn handle_query(&self, id: i32) -> Result<bool> {
        Ok(self.active_ids.contains(&id))
    }

    async fn handle_batch_allocate(&self, count: usize) -> Result<Vec<i32>> {
        let mut ids = Vec::with_capacity(count);

        for _ in 0..count {
            match self.handle_allocate().await {
                Ok(id) => ids.push(id),
                Err(e) => {
                    // 如果部分分配失败，回滚已分配的ID
                    for allocated_id in &ids {
                        let _ = self.handle_recycle(*allocated_id).await;
                    }
                    return Err(e);
                }
            }
        }

        Ok(ids)
    }

    async fn handle_batch_recycle(&self, ids: Vec<i32>) -> Result<usize> {
        let mut recycled_count = 0;

        for id in ids {
            if self.handle_recycle(id).await? {
                recycled_count += 1;
            }
        }

        Ok(recycled_count)
    }
}

/// 分配器句柄
#[derive(Clone, Debug)]
pub struct AllocatorHandle {
    request_tx: mpsc::Sender<AllocatorRequest>,
    metrics: Arc<AllocatorMetrics>,
}

impl AllocatorHandle {
    /// 分配新的实体ID
    pub async fn allocate(&self) -> Result<i32> {
        let (response_tx, response_rx) = oneshot::channel();

        self.request_tx
            .send(AllocatorRequest::Allocate {
                response: response_tx,
            })
            .await
            .map_err(|e| anyhow!("发送分配请求失败: {}", e))?;

        response_rx
            .await
            .map_err(|e| anyhow!("接收响应失败: {}", e))?
    }

    /// 回收实体ID
    pub async fn recycle(&self, id: i32) -> Result<bool> {
        let (response_tx, response_rx) = oneshot::channel();

        self.request_tx
            .send(AllocatorRequest::Recycle {
                id,
                response: response_tx,
            })
            .await
            .map_err(|e| anyhow!("发送回收请求失败: {}", e))?;

        response_rx
            .await
            .map_err(|e| anyhow!("接收响应失败: {}", e))?
    }

    /// 查询ID是否活跃
    pub async fn query(&self, id: i32) -> Result<bool> {
        let (response_tx, response_rx) = oneshot::channel();

        self.request_tx
            .send(AllocatorRequest::Query {
                id,
                response: response_tx,
            })
            .await
            .map_err(|e| anyhow!("发送查询请求失败: {}", e))?;

        response_rx
            .await
            .map_err(|e| anyhow!("接收响应失败: {}", e))?
    }

    /// 批量分配ID
    pub async fn batch_allocate(&self, count: usize) -> Result<Vec<i32>> {
        let (response_tx, response_rx) = oneshot::channel();

        self.request_tx
            .send(AllocatorRequest::BatchAllocate {
                count,
                response: response_tx,
            })
            .await
            .map_err(|e| anyhow!("发送批量分配请求失败: {}", e))?;

        response_rx
            .await
            .map_err(|e| anyhow!("接收响应失败: {}", e))?
    }

    /// 批量回收ID
    pub async fn batch_recycle(&self, ids: Vec<i32>) -> Result<usize> {
        let (response_tx, response_rx) = oneshot::channel();

        self.request_tx
            .send(AllocatorRequest::BatchRecycle {
                ids,
                response: response_tx,
            })
            .await
            .map_err(|e| anyhow!("发送批量回收请求失败: {}", e))?;

        response_rx
            .await
            .map_err(|e| anyhow!("接收响应失败: {}", e))?
    }

    /// 关闭分配器
    pub async fn shutdown(&self) -> Result<()> {
        self.request_tx
            .send(AllocatorRequest::Shutdown)
            .await
            .map_err(|e| anyhow!("发送关闭请求失败: {}", e))?;
        Ok(())
    }

    /// 获取性能指标
    pub fn get_metrics(&self) -> AllocatorMetricsSnapshot {
        let allocations = self.metrics.total_allocations.load(Ordering::Relaxed);
        let recycles = self.metrics.total_recycles.load(Ordering::Relaxed);
        let queries = self.metrics.total_queries.load(Ordering::Relaxed);

        let allocation_avg = if allocations > 0 {
            self.metrics.allocation_duration.load(Ordering::Relaxed) / allocations
        } else {
            0
        };

        let recycle_avg = if recycles > 0 {
            self.metrics.recycle_duration.load(Ordering::Relaxed) / recycles
        } else {
            0
        };

        let query_avg = if queries > 0 {
            self.metrics.query_duration.load(Ordering::Relaxed) / queries
        } else {
            0
        };

        AllocatorMetricsSnapshot {
            total_allocations: allocations,
            total_recycles: recycles,
            total_queries: queries,
            average_allocation_time_us: allocation_avg,
            average_recycle_time_us: recycle_avg,
            average_query_time_us: query_avg,
        }
    }

    /// 获取分配器状态
    pub async fn get_status(&self) -> AllocatorStatus {
        // 由于我们无法直接访问内部状态，这里返回基础状态
        // 在实际使用中，可能需要添加专门的Status请求类型
        AllocatorStatus { is_running: true }
    }
}

/// 性能指标快照
#[derive(Debug, Clone)]
pub struct AllocatorMetricsSnapshot {
    pub total_allocations: u64,
    pub total_recycles: u64,
    pub total_queries: u64,
    pub average_allocation_time_us: u64,
    pub average_recycle_time_us: u64,
    pub average_query_time_us: u64,
}

/// 分配器状态
#[derive(Debug, Clone)]
pub struct AllocatorStatus {
    pub is_running: bool,
}

/// 创建多个分配器实例以提高并发性能
#[derive(Clone, Debug)]
pub struct EntityAllocatorCluster {
    allocators: Vec<AllocatorHandle>,
    current_index: Arc<AtomicI32>,
    cluster_id: i32,
}

impl EntityAllocatorCluster {
    pub fn new(size: usize) -> (Self, Vec<EntityIdAllocator>) {
        let mut allocators = Vec::with_capacity(size);
        let mut handles = Vec::with_capacity(size);

        // 为每个分配器设置不同的起始ID，避免冲突
        let base_id = (rand::random::<i32>() % 1_000_000).abs(); // 随机基础ID，避免多集群冲突

        for i in 0..size {
            let (allocator, handle) =
                Self::create_allocator_with_offset(base_id + i as i32 * 1_000_000);
            allocators.push(allocator);
            handles.push(handle);
        }

        let cluster = EntityAllocatorCluster {
            allocators: handles,
            current_index: Arc::new(AtomicI32::new(0)),
            cluster_id: base_id,
        };

        (cluster, allocators)
    }

    /// 创建带有ID偏移的分配器
    fn create_allocator_with_offset(offset: i32) -> (EntityIdAllocator, AllocatorHandle) {
        let (request_tx, request_rx) = mpsc::channel(10000);

        let allocator = EntityIdAllocator {
            next_id: Arc::new(AtomicI32::new(offset + 1)), // 从偏移+1开始
            recycled_ids: Arc::new(crossbeam::queue::SegQueue::new()),
            active_ids: Arc::new(dashmap::DashSet::new()),
            metrics: Arc::new(AllocatorMetrics {
                total_allocations: AtomicU64::new(0),
                total_recycles: AtomicU64::new(0),
                total_queries: AtomicU64::new(0),
                allocation_duration: AtomicU64::new(0),
                recycle_duration: AtomicU64::new(0),
                query_duration: AtomicU64::new(0),
            }),
            request_rx,
        };

        let handle = AllocatorHandle {
            request_tx,
            metrics: allocator.metrics.clone(),
        };

        (allocator, handle)
    }

    /// 轮询选择分配器
    fn next_allocator(&self) -> &AllocatorHandle {
        let index = (self.current_index.fetch_add(1, Ordering::Relaxed).abs() as usize)
            % self.allocators.len();
        &self.allocators[index]
    }

    /// 分配新的实体ID
    pub async fn allocate(&self) -> Result<i32> {
        self.next_allocator().allocate().await
    }

    /// 回收实体ID
    pub async fn recycle(&self, id: i32) -> Result<bool> {
        self.next_allocator().recycle(id).await
    }

    /// 查询ID是否活跃
    pub async fn query(&self, id: i32) -> Result<bool> {
        self.next_allocator().query(id).await
    }

    /// 批量分配ID
    pub async fn batch_allocate(&self, count: usize) -> Result<Vec<i32>> {
        self.next_allocator().batch_allocate(count).await
    }

    /// 批量回收ID
    pub async fn batch_recycle(&self, ids: Vec<i32>) -> Result<usize> {
        self.next_allocator().batch_recycle(ids).await
    }

    /// 关闭所有分配器
    pub async fn shutdown(&self) -> Result<()> {
        for allocator in &self.allocators {
            let _ = allocator.shutdown().await;
        }
        Ok(())
    }

    /// 获取所有分配器的性能指标
    pub fn get_metrics(&self) -> Vec<AllocatorMetricsSnapshot> {
        self.allocators.iter().map(|a| a.get_metrics()).collect()
    }
}

/// 便捷的创建函数
pub fn create_entity_id_allocator() -> (EntityIdAllocator, AllocatorHandle) {
    EntityIdAllocator::new()
}

pub fn create_entity_allocator_cluster(
    size: usize,
) -> (EntityAllocatorCluster, Vec<EntityIdAllocator>) {
    EntityAllocatorCluster::new(size)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicI32, Ordering};
    use tokio::time::{Duration, timeout};

    #[tokio::test]
    async fn test_basic_functionality() {
        let (allocator, handle) = create_entity_id_allocator();

        // 启动分配器
        let allocator_handle = tokio::spawn(async move {
            allocator.run().await.unwrap();
        });

        // 测试分配
        let result = handle.allocate().await;
        assert!(result.is_ok());
        let id = result.unwrap();
        assert_eq!(id, 1);

        // 测试查询
        let query_result = handle.query(1).await;
        assert!(query_result.is_ok());
        assert!(query_result.unwrap());

        // 测试回收
        let recycle_result = handle.recycle(1).await;
        assert!(recycle_result.is_ok());
        assert!(recycle_result.unwrap());

        // 测试回收后查询
        let query_result = handle.query(1).await;
        assert!(query_result.is_ok());
        assert!(!query_result.unwrap());

        // 关闭分配器
        handle.shutdown().await.unwrap();
        let _ = allocator_handle.await;
    }

    #[tokio::test]
    async fn test_id_reuse() {
        let (allocator, handle) = create_entity_id_allocator();

        // 启动分配器
        let allocator_handle = tokio::spawn(async move {
            allocator.run().await.unwrap();
        });

        // 分配并回收一些ID
        let id1 = handle.allocate().await.unwrap();
        let id2 = handle.allocate().await.unwrap();

        handle.recycle(id1).await.unwrap();
        handle.recycle(id2).await.unwrap();

        // 新分配的ID应该优先使用回收的ID
        let new_id1 = handle.allocate().await.unwrap();
        let new_id2 = handle.allocate().await.unwrap();

        // 回收的ID应该被重用（顺序可能不同，但值应该是回收的ID）
        let recycled_ids = vec![id1, id2];
        assert!(recycled_ids.contains(&new_id1));
        assert!(recycled_ids.contains(&new_id2));

        // 关闭分配器
        handle.shutdown().await.unwrap();
        let _ = allocator_handle.await;
    }

    #[tokio::test]
    async fn test_batch_operations() {
        let (allocator, handle) = create_entity_id_allocator();

        // 启动分配器
        let allocator_handle = tokio::spawn(async move {
            allocator.run().await.unwrap();
        });

        // 测试批量分配
        let batch_result = handle.batch_allocate(5).await;
        assert!(batch_result.is_ok());
        let ids = batch_result.unwrap();
        assert_eq!(ids.len(), 5);

        // 验证所有ID都是唯一的
        let mut unique_ids = std::collections::HashSet::new();
        for id in &ids {
            unique_ids.insert(id);
        }
        assert_eq!(unique_ids.len(), 5);

        // 测试批量回收
        let recycle_result = handle.batch_recycle(ids.clone()).await;
        assert!(recycle_result.is_ok());
        assert_eq!(recycle_result.unwrap(), 5);

        // 验证回收后ID不再活跃
        for id in ids {
            let query_result = handle.query(id).await.unwrap();
            assert!(!query_result);
        }

        // 关闭分配器
        handle.shutdown().await.unwrap();
        let _ = allocator_handle.await;
    }

    /// 高性能30万并发测试 - 集群版本
    #[tokio::test(flavor = "multi_thread", worker_threads = 16)]
    async fn test_high_performance_300k_concurrent_cluster() {
        const TOTAL_REQUESTS: usize = 300_000;
        const ALLOCATOR_COUNT: usize = 8; // 使用8个分配器实例
        const TIMEOUT_SECONDS: u64 = 10; // 10秒超时

        println!("\n=== 高性能30万并发测试（集群版本）===");
        println!("分配器数量: {}", ALLOCATOR_COUNT);
        println!("总请求数: {}", TOTAL_REQUESTS);

        let (cluster, allocators) = create_entity_allocator_cluster(ALLOCATOR_COUNT);
        let success_count = Arc::new(AtomicI32::new(0));
        let error_count = Arc::new(AtomicI32::new(0));

        // 启动所有分配器
        let mut allocator_handles = Vec::new();
        for allocator in allocators {
            let handle = tokio::spawn(async move {
                if let Err(e) = allocator.run().await {
                    eprintln!("分配器运行错误: {}", e);
                }
            });
            allocator_handles.push(handle);
        }

        // 给分配器启动时间
        tokio::time::sleep(Duration::from_millis(100)).await;

        let start_time = std::time::Instant::now();

        // 使用信号量控制并发数，避免瞬间创建过多任务
        let semaphore = Arc::new(Semaphore::new(10000)); // 限制同时运行的任务数

        let mut handles = Vec::with_capacity(TOTAL_REQUESTS);

        for i in 0..TOTAL_REQUESTS {
            let cluster_clone = cluster.clone(); // 现在可以正常clone了
            let success_clone = Arc::clone(&success_count);
            let error_clone = Arc::clone(&error_count);
            let semaphore_clone = Arc::clone(&semaphore);

            let handle = tokio::spawn(async move {
                let _permit = semaphore_clone.acquire().await;

                match timeout(
                    Duration::from_secs(TIMEOUT_SECONDS),
                    cluster_clone.allocate(),
                )
                .await
                {
                    Ok(Ok(id)) => {
                        assert!(id > 0);
                        success_clone.fetch_add(1, Ordering::Relaxed);

                        // 立即回收部分实体（20%）
                        if i % 5 == 0 {
                            let _ = cluster_clone.recycle(id).await;
                        }
                    }
                    Ok(Err(e)) => {
                        if i < 10 {
                            eprintln!("请求 {} 失败: {}", i, e);
                        }
                        error_clone.fetch_add(1, Ordering::Relaxed);
                    }
                    Err(_) => {
                        if i < 10 {
                            eprintln!("请求 {} 超时", i);
                        }
                        error_clone.fetch_add(1, Ordering::Relaxed);
                    }
                }
            });

            handles.push(handle);

            // 每创建10000个任务输出进度
            if i % 10000 == 0 && i > 0 {
                println!("已创建 {} 个任务...", i);
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
        }

        println!("所有任务已创建，等待完成...");

        // 等待所有任务完成
        let join_results = futures::future::join_all(handles).await;

        // 检查任务结果
        let mut panicked_tasks = 0;
        for result in join_results {
            if let Err(e) = result {
                eprintln!("任务panic: {}", e);
                panicked_tasks += 1;
            }
        }

        let elapsed = start_time.elapsed();
        let total_success = success_count.load(Ordering::Relaxed);
        let total_errors = error_count.load(Ordering::Relaxed);

        println!("\n=== 测试结果 ===");
        println!("总请求数: {}", TOTAL_REQUESTS);
        println!("成功请求: {}", total_success);
        println!("失败请求: {}", total_errors);
        println!("panic任务: {}", panicked_tasks);
        println!("总耗时: {:.2}秒", elapsed.as_secs_f64());
        println!("QPS: {:.2}", total_success as f64 / elapsed.as_secs_f64());

        // 输出性能指标
        let metrics = cluster.get_metrics();
        for (i, metric) in metrics.iter().enumerate() {
            println!(
                "分配器 {} - 分配: {}, 平均耗时: {}μs",
                i, metric.total_allocations, metric.average_allocation_time_us
            );
        }

        // 验证性能要求
        assert!(
            elapsed.as_secs() <= TIMEOUT_SECONDS,
            "测试超时！预期 {} 秒内完成，实际用了 {} 秒",
            TIMEOUT_SECONDS,
            elapsed.as_secs()
        );

        // 成功率应该至少达到99%
        let success_rate = total_success as f64 / TOTAL_REQUESTS as f64;
        println!("成功率: {:.2}%", success_rate * 100.0);
        assert!(
            success_rate >= 0.99,
            "成功率过低: {:.2}%",
            success_rate * 100.0
        );

        // 关闭集群
        cluster.shutdown().await.unwrap();

        // 等待分配器停止
        for handle in allocator_handles {
            let _ = handle.await;
        }

        println!("高性能测试通过！");
    }

    /// 单分配器性能测试
    #[tokio::test(flavor = "multi_thread", worker_threads = 8)]
    async fn test_single_allocator_performance() {
        const REQUESTS: usize = 50_000;
        const TIMEOUT_SECONDS: u64 = 5;

        println!("\n=== 单分配器性能测试 ===");
        println!("请求数: {}", REQUESTS);

        let (allocator, handle) = create_entity_id_allocator();
        let success_count = Arc::new(AtomicI32::new(0));

        // 启动分配器
        let allocator_handle = tokio::spawn(async move {
            allocator.run().await.unwrap();
        });

        tokio::time::sleep(Duration::from_millis(100)).await;

        let start_time = std::time::Instant::now();

        let semaphore = Arc::new(Semaphore::new(2000));
        let mut handles = Vec::with_capacity(REQUESTS);

        for i in 0..REQUESTS {
            let handle_clone = handle.clone();
            let success_clone = Arc::clone(&success_count);
            let semaphore_clone = Arc::clone(&semaphore);

            let task_handle = tokio::spawn(async move {
                let _permit = semaphore_clone.acquire().await;

                match timeout(
                    Duration::from_secs(TIMEOUT_SECONDS),
                    handle_clone.allocate(),
                )
                .await
                {
                    Ok(Ok(_)) => {
                        success_clone.fetch_add(1, Ordering::Relaxed);
                    }
                    Ok(Err(e)) => {
                        if i < 5 {
                            eprintln!("请求 {} 失败: {}", i, e);
                        }
                    }
                    Err(_) => {
                        if i < 5 {
                            eprintln!("请求 {} 超时", i);
                        }
                    }
                }
            });

            handles.push(task_handle);
        }

        // 等待所有任务完成
        for handle in handles {
            let _ = handle.await;
        }

        let elapsed = start_time.elapsed();
        let total_success = success_count.load(Ordering::Relaxed);

        println!("\n=== 单分配器测试结果 ===");
        println!("总请求数: {}", REQUESTS);
        println!("成功请求: {}", total_success);
        println!("总耗时: {:.2}秒", elapsed.as_secs_f64());
        println!("QPS: {:.2}", total_success as f64 / elapsed.as_secs_f64());

        // 获取性能指标
        let metrics = handle.get_metrics();
        println!("平均分配耗时: {}μs", metrics.average_allocation_time_us);

        assert!(
            elapsed.as_secs() <= TIMEOUT_SECONDS,
            "测试超时！预期 {} 秒内完成，实际用了 {} 秒",
            TIMEOUT_SECONDS,
            elapsed.as_secs()
        );

        // 关闭分配器
        handle.shutdown().await.unwrap();
        let _ = allocator_handle.await;

        println!("单分配器测试通过！");
    }

    /// 混合操作压力测试
    #[tokio::test(flavor = "multi_thread", worker_threads = 12)]
    async fn test_mixed_operations_under_load() {
        const OPERATIONS: usize = 100_000;
        const ALLOCATOR_COUNT: usize = 4;

        println!("\n=== 混合操作压力测试 ===");
        println!("总操作数: {}", OPERATIONS);
        println!("分配器数量: {}", ALLOCATOR_COUNT);

        let (cluster, allocators) = create_entity_allocator_cluster(ALLOCATOR_COUNT);
        let completed_ops = Arc::new(AtomicI32::new(0));

        // 启动所有分配器
        let mut allocator_handles = Vec::new();
        for allocator in allocators {
            let handle = tokio::spawn(async move {
                allocator.run().await.unwrap();
            });
            allocator_handles.push(handle);
        }

        tokio::time::sleep(Duration::from_millis(100)).await;

        let start_time = std::time::Instant::now();
        let semaphore = Arc::new(Semaphore::new(5000));
        let mut handles = Vec::new();

        for i in 0..OPERATIONS {
            let cluster_clone = cluster.clone();
            let completed_clone = Arc::clone(&completed_ops);
            let semaphore_clone = Arc::clone(&semaphore);

            let handle = tokio::spawn(async move {
                let _permit = semaphore_clone.acquire().await;

                // 随机选择操作类型
                let op_type = i % 4;

                match op_type {
                    0 => {
                        // 分配操作
                        if cluster_clone.allocate().await.is_ok() {
                            completed_clone.fetch_add(1, Ordering::Relaxed);
                        }
                    }
                    1 => {
                        // 分配并立即回收
                        if let Ok(id) = cluster_clone.allocate().await {
                            if cluster_clone.recycle(id).await.is_ok() {
                                completed_clone.fetch_add(1, Ordering::Relaxed);
                            }
                        }
                    }
                    2 => {
                        // 查询操作
                        let _ = cluster_clone.query((i % 1000 + 1) as i32).await;
                        completed_clone.fetch_add(1, Ordering::Relaxed);
                    }
                    3 => {
                        // 回收操作
                        let _ = cluster_clone.recycle((i % 1000 + 1) as i32).await;
                        completed_clone.fetch_add(1, Ordering::Relaxed);
                    }
                    _ => unreachable!(),
                }
            });

            handles.push(handle);

            if i % 20000 == 0 && i > 0 {
                println!("已创建 {} 个混合操作任务...", i);
            }
        }

        // 等待所有操作完成
        for handle in handles {
            let _ = handle.await;
        }

        let elapsed = start_time.elapsed();
        let total_completed = completed_ops.load(Ordering::Relaxed);

        println!("\n=== 混合操作测试结果 ===");
        println!("总操作数: {}", OPERATIONS);
        println!("完成操作: {}", total_completed);
        println!("总耗时: {:.2}秒", elapsed.as_secs_f64());
        println!("OPS: {:.2}", total_completed as f64 / elapsed.as_secs_f64());

        // 输出性能指标
        let metrics = cluster.get_metrics();
        for (i, metric) in metrics.iter().enumerate() {
            println!(
                "分配器 {} - 分配: {}, 回收: {}, 查询: {}",
                i, metric.total_allocations, metric.total_recycles, metric.total_queries
            );
        }

        assert!(
            total_completed as usize >= OPERATIONS * 9 / 10, // 允许10%的失败率
            "操作完成率过低: {}/{}",
            total_completed,
            OPERATIONS
        );

        cluster.shutdown().await.unwrap();
        for handle in allocator_handles {
            let _ = handle.await;
        }

        println!("混合操作测试通过！");
    }

    /// 高性能1亿并发测试 - 集群版本
    #[tokio::test(flavor = "multi_thread", worker_threads = 64)]
    async fn test_high_performance_1m_concurrent_cluster() {
        const TOTAL_REQUESTS: usize = 1_000_000;
        const ALLOCATOR_COUNT: usize = 64; // 使用64个分配器实例
        const TIMEOUT_SECONDS: u64 = 10; // 10秒超时

        println!("\n=== 高性能100万并发测试（集群版本）===");
        println!("分配器数量: {}", ALLOCATOR_COUNT);
        println!("总请求数: {}", TOTAL_REQUESTS);

        let (cluster, allocators) = create_entity_allocator_cluster(ALLOCATOR_COUNT);
        let success_count = Arc::new(AtomicI32::new(0));
        let error_count = Arc::new(AtomicI32::new(0));

        // 启动所有分配器
        let mut allocator_handles = Vec::new();
        for allocator in allocators {
            let handle = tokio::spawn(async move {
                if let Err(e) = allocator.run().await {
                    eprintln!("分配器运行错误: {}", e);
                }
            });
            allocator_handles.push(handle);
        }

        // 给分配器启动时间
        tokio::time::sleep(Duration::from_millis(100)).await;

        let start_time = std::time::Instant::now();

        // 使用信号量控制并发数，避免瞬间创建过多任务
        let semaphore = Arc::new(Semaphore::new(TOTAL_REQUESTS)); // 限制同时运行的任务数

        let mut handles = Vec::with_capacity(TOTAL_REQUESTS);

        for i in 0..TOTAL_REQUESTS {
            let cluster_clone = cluster.clone(); // 现在可以正常clone了
            let success_clone = Arc::clone(&success_count);
            let error_clone = Arc::clone(&error_count);
            let semaphore_clone = Arc::clone(&semaphore);

            let handle = tokio::spawn(async move {
                let _permit = semaphore_clone.acquire().await;

                match timeout(
                    Duration::from_secs(TIMEOUT_SECONDS),
                    cluster_clone.allocate(),
                )
                .await
                {
                    Ok(Ok(id)) => {
                        assert!(id > 0);
                        success_clone.fetch_add(1, Ordering::Relaxed);

                        // 立即回收部分实体（20%）
                        if i % 5 == 0 {
                            let _ = cluster_clone.recycle(id).await;
                        }
                    }
                    Ok(Err(e)) => {
                        if i < 10 {
                            eprintln!("请求 {} 失败: {}", i, e);
                        }
                        error_clone.fetch_add(1, Ordering::Relaxed);
                    }
                    Err(_) => {
                        if i < 10 {
                            eprintln!("请求 {} 超时", i);
                        }
                        error_clone.fetch_add(1, Ordering::Relaxed);
                    }
                }
            });

            handles.push(handle);

            // 每创建10000个任务输出进度
            if i % 10000 == 0 && i > 0 {
                println!("已创建 {} 个任务...", i);
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
        }

        println!("所有任务已创建，等待完成...");

        // 等待所有任务完成
        let join_results = futures::future::join_all(handles).await;

        // 检查任务结果
        let mut panicked_tasks = 0;
        for result in join_results {
            if let Err(e) = result {
                eprintln!("任务panic: {}", e);
                panicked_tasks += 1;
            }
        }

        let elapsed = start_time.elapsed();
        let total_success = success_count.load(Ordering::Relaxed);
        let total_errors = error_count.load(Ordering::Relaxed);

        println!("\n=== 测试结果 ===");
        println!("总请求数: {}", TOTAL_REQUESTS);
        println!("成功请求: {}", total_success);
        println!("失败请求: {}", total_errors);
        println!("panic任务: {}", panicked_tasks);
        println!("总耗时: {:.2}秒", elapsed.as_secs_f64());
        println!("QPS: {:.2}", total_success as f64 / elapsed.as_secs_f64());

        // 输出性能指标
        let metrics = cluster.get_metrics();
        for (i, metric) in metrics.iter().enumerate() {
            println!(
                "分配器 {} - 分配: {}, 平均耗时: {}μs",
                i, metric.total_allocations, metric.average_allocation_time_us
            );
        }

        // 验证性能要求
        assert!(
            elapsed.as_secs() <= TIMEOUT_SECONDS,
            "测试超时！预期 {} 秒内完成，实际用了 {} 秒",
            TIMEOUT_SECONDS,
            elapsed.as_secs()
        );

        // 成功率应该至少达到99%
        let success_rate = total_success as f64 / TOTAL_REQUESTS as f64;
        println!("成功率: {:.2}%", success_rate * 100.0);
        assert!(
            success_rate >= 0.99,
            "成功率过低: {:.2}%",
            success_rate * 100.0
        );

        // 关闭集群
        cluster.shutdown().await.unwrap();

        // 等待分配器停止
        for handle in allocator_handles {
            let _ = handle.await;
        }

        println!("高性能测试通过！");
    }

    /// 内存稳定性测试
    #[tokio::test]
    async fn test_memory_stability() {
        const ITERATIONS: usize = 10;
        const REQUESTS_PER_ITERATION: usize = 10_000;

        println!("\n=== 内存稳定性测试 ===");

        let (cluster, allocators) = create_entity_allocator_cluster(2);

        // 启动分配器
        let mut allocator_handles = Vec::new();
        for allocator in allocators {
            let handle = tokio::spawn(async move {
                allocator.run().await.unwrap();
            });
            allocator_handles.push(handle);
        }

        tokio::time::sleep(Duration::from_millis(100)).await;

        // 记录初始内存（近似值）
        let initial_memory = get_memory_usage();
        println!("初始内存使用: {} KB", initial_memory);

        for iteration in 0..ITERATIONS {
            let mut ids = Vec::new();

            // 分配实体
            for _ in 0..REQUESTS_PER_ITERATION {
                if let Ok(id) = cluster.allocate().await {
                    ids.push(id);
                }
            }

            // 回收一半实体
            for id in ids.drain(..REQUESTS_PER_ITERATION / 2) {
                let _ = cluster.recycle(id).await;
            }

            let current_memory = get_memory_usage();
            println!(
                "迭代 {} 内存使用: {} KB (增长: {} KB)",
                iteration,
                current_memory,
                current_memory - initial_memory
            );

            // 短暂休息
            tokio::time::sleep(Duration::from_millis(50)).await;
        }

        // 回收剩余实体
        let final_memory = get_memory_usage();
        println!(
            "最终内存使用: {} KB (总增长: {} KB)",
            final_memory,
            final_memory - initial_memory
        );

        // 验证内存增长在合理范围内（小于5MB）
        assert!(
            final_memory - initial_memory < 5 * 1024,
            "内存增长过多: {} KB",
            final_memory - initial_memory
        );

        cluster.shutdown().await.unwrap();
        for handle in allocator_handles {
            let _ = handle.await;
        }

        println!("内存稳定性测试通过！");
    }

    // 辅助函数：获取当前进程内存使用（近似值）
    fn get_memory_usage() -> u64 {
        #[cfg(target_os = "linux")]
        {
            if let Ok(contents) = std::fs::read_to_string("/proc/self/statm") {
                if let Some(size) = contents.split_whitespace().next() {
                    if let Ok(pages) = size.parse::<u64>() {
                        return pages * 4; // 假设页大小为4KB
                    }
                }
            }
            0
        }

        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            use std::process::Command;

            let pid = std::process::id();
            let output = Command::new("cmd")
                .args(&[
                    "/C",
                    "tasklist",
                    "/fi",
                    &format!("PID eq {}", pid),
                    "/fo",
                    "csv",
                    "/nh",
                ])
                .output();

            if let Ok(output) = output {
                if let Ok(output_str) = String::from_utf8(output.stdout) {
                    let parts: Vec<&str> = output_str.split(',').collect();
                    if parts.len() >= 5 {
                        if let Ok(mem_kb) = parts[4]
                            .trim_matches('"')
                            .replace(" K", "")
                            .replace(",", "")
                            .parse::<u64>()
                        {
                            return mem_kb * 1024; // 转换为字节
                        }
                    }
                }
            }
            0
        }

        #[cfg(not(any(target_os = "linux", target_os = "windows")))]
        {
            0
        }
    }

    /// 测试批量操作的正确性
    #[tokio::test]
    async fn test_batch_correctness() {
        let (allocator, handle) = create_entity_id_allocator();

        let allocator_handle = tokio::spawn(async move {
            allocator.run().await.unwrap();
        });

        // 测试批量分配10个ID
        let batch = handle.batch_allocate(10).await.unwrap();
        assert_eq!(batch.len(), 10);

        // 验证所有ID都是唯一的
        let mut seen = std::collections::HashSet::new();
        for &id in &batch {
            assert!(!seen.contains(&id));
            seen.insert(id);

            // 验证ID是活跃的
            assert!(handle.query(id).await.unwrap());
        }

        // 批量回收
        let recycled_count = handle.batch_recycle(batch.clone()).await.unwrap();
        assert_eq!(recycled_count, 10);

        // 验证所有ID都被回收
        for id in batch {
            assert!(!handle.query(id).await.unwrap());
        }

        handle.shutdown().await.unwrap();
        let _ = allocator_handle.await;
    }

    /// 测试集群的Clone功能
    #[tokio::test]
    async fn test_cluster_clone() {
        let (cluster, allocators) = create_entity_allocator_cluster(2);

        // 启动分配器
        let mut allocator_handles = Vec::new();
        for allocator in allocators {
            let handle = tokio::spawn(async move {
                allocator.run().await.unwrap();
            });
            allocator_handles.push(handle);
        }

        tokio::time::sleep(Duration::from_millis(100)).await;

        // 测试克隆集群
        let cluster_clone = cluster.clone();

        // 使用原始集群分配多个ID
        let mut ids_from_original = Vec::new();
        for _ in 0..5 {
            let id = cluster.allocate().await.unwrap();
            ids_from_original.push(id);
        }

        // 使用克隆的集群分配多个ID
        let mut ids_from_clone = Vec::new();
        for _ in 0..5 {
            let id = cluster_clone.allocate().await.unwrap();
            ids_from_clone.push(id);
        }

        // 所有ID都应该有效
        for &id in &ids_from_original {
            assert!(id > 0);
        }
        for &id in &ids_from_clone {
            assert!(id > 0);
        }

        // 检查是否有重复ID（由于集群中的分配器有不同起始点，应该没有重复）
        let all_ids: Vec<i32> = ids_from_original
            .iter()
            .chain(ids_from_clone.iter())
            .cloned()
            .collect();
        let unique_ids: std::collections::HashSet<i32> = all_ids.iter().cloned().collect();
        assert_eq!(
            all_ids.len(),
            unique_ids.len(),
            "发现重复的ID: {:?}",
            all_ids
        );

        // 使用克隆的集群查询原始集群分配的ID
        for &id in &ids_from_original {
            let exists = cluster_clone.query(id).await.unwrap();
            assert!(exists, "ID {} 应该在克隆集群中可查询", id);
        }

        // 使用原始集群查询克隆集群分配的ID
        for &id in &ids_from_clone {
            let exists = cluster.query(id).await.unwrap();
            assert!(exists, "ID {} 应该在原始集群中可查询", id);
        }

        cluster.shutdown().await.unwrap();
        for handle in allocator_handles {
            let _ = handle.await;
        }
    }
}
