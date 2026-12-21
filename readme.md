# Qexed
量子存在态 (Quantum Existence State)

一个基于Rust所开发的我的世界服务端。
参考了 FerrumC 等众多项目制作
> 目前版本对应:1.21.8

> 聊天群(QQ):524167891

~~该项目基于Redis与MongoDB制作,因此使用前需部署MongoDB和Redis服务器~~

~~ - Redis: 用于缓存区块以及玩家信息~~
~~ - MongoDB: 存储玩家数据~~
## 项目运作原理
# 代理支持部分警告
如果你要支持代理,必须启用 ip_forward 选项,否则Qexed不认客户端直接拒绝连接。
# 计划
下面根据我的世界java服网络数据包协议的进服顺序安排开发计划
- 登录阶段
    - [ ] Handshake
        - [x] 跳转 Status 阶段
        - [x] 跳转 Login 阶段
        - [ ] 代理支持
    - [x] StatusRequest
        - [ ] Ping
        - [x] 自定义 Ping 头像
    - [ ] Login
        - [x] Mojang 正版验证
        - [x] 解压缩
        - [ ] 加解密
        - [x] 离线模式登录
        - [x] 跳转 Configuration 阶段
        - [x] 断开连接数据包
    - [ ] Configuration
        - [ ] 收发 Plugin_Message 事件
        - [x] SelectKnownPacks 数据包读写
        - [ ] 自定义材质包支持
        - [ ] 自定义资源包支持
        - [x] RegistryData 数据包支持
        - [x] 注册表
        - [ ] forge 支持
        - [ ] geyser 支持
        - [ ] BungeeMuster 消息通道支持
    - [x] play
        - [x] 玩家实体id分配
        - [ ] MongoDB 支持
        - [ ] Login 
        - [ ] 进服
        

- 游戏阶段
    - [ ] 会话保持
    - [x] 实体ID分配
    - [ ] 实体UUID与ID映射管理表
    - [ ] 广播消息
    - [ ] 插件消息
    - [ ] 插件SDK
    - [ ] 权限组
    - [ ] 命令
    - [ ] 地图加载与管理
    - [ ] 地形生成
    - [ ] 进服时游戏模式的设置
    - [ ] 地形生成器
    - [ ] 全局HashMap(不是地图)
    - [ ] event_status 
    - [ ] 聊天收发
    - [ ] Display_slots
    - 

## 下面是明确计划不实现的内容
### Display_slots 列表 槽
原因:
Qexed是针对分布式计算集群实现的,显示所有玩家显然不现实。
故 Display_slots 我们将默认值设置为 玩家数,dps 等内容。
你也可以写插件支持原版列表
# 插件开发
暂时没写到这里(只要兼容wasm就都可以使用)
兼容性计划如下:
| 编程语言 | 支持情况 |
| --- | --- |
| Rust | [ ] |
| Golang | [ ] |
| Python(原生wasm) | 不做官方支持(性能原因) |
| Python(Apollo 1.0) | 不支持 |
| Java(Spigot Api / Apollo 2.0) | 暂时不做支持(懒,优先支持Rust) |
| C/C++ | 暂时不做支持(懒,优先支持Rust) |
| lua | 不支持 |

> 注:Apollo 是网易基岩版服务端,其编写的python插件不适用此服务端
> 再者Apollo 开发者相对来说太少了,并且我们还没办法测试是否可用。
> 故不对 Apollo 做适配。
> 注: 基岩版插件丢java版咋可能能运行啊。原理都不一样。没法搞
# 自定义ping头像
参考格式，64*64大小的。
自己网上随便自己生成一个就行。这里我随便帖个链接自己去转换
[https://www.lddgo.net/convert/imagebasesix](https://www.lddgo.net/convert/imagebasesix)

开头是这样的就对了

> data:image/png;base64,

# Forge模组兼容性
> 注:此部分尚未制作
>
> 不打算兼容