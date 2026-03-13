# 依赖

## OPENSSL
需要设置以下环境变量
OPENSSL_DIR
OPENSSL_INCLUDE_DIR
OPENSSL_LIB_DIR

*其中OPENSSL_LIB_DIR在某些OPENSSL版本中会存在三个不同的版本：MD、MDd、MT、MTd*

在Rust（MSVC工具链）中，选择MT还是MD取决于你的具体需求，并不存在绝对的“更好”。默认情况下，Rust使用动态CRT（MD/MDd），这是为了方便和兼容性。下面我们分析两者的区别，以及何时应该选择MT。

### 1. MD（动态CRT）与MT（静态CRT）的对比

| 特性                | MD（动态链接CRT）                      | MT（静态链接CRT）                           |
|---------------------|--------------------------------------|--------------------------------------------|
| **运行时依赖**       | 需要系统提供`vcruntime140.dll`等（通常已存在） | 无额外DLL依赖，单个可执行文件即可运行           |
| **文件大小**         | 较小，因为CRT代码不包含在exe中         | 较大，因为CRT代码被静态链接进exe               |
| **内存占用**         | 多个进程共享同一份CRT DLL（节省内存）   | 每个进程独立拥有CRT代码（可能增加内存占用）      |
| **CRT更新**          | 更新系统CRT即可让所有应用受益           | 必须重新编译应用才能获得更新                    |
| **与其他库的兼容性**  | 所有动态链接CRT的库使用同一份CRT，通常更安全 | 如果两个库静态链接了不同版本的CRT，可能导致冲突   |
| **调试**             | Debug版本（MDd）可以方便地调试CRT内部   | 静态链接的Debug版本同样可调试，但调试信息更大     |

### 2. Rust的默认行为
- `x86_64-pc-windows-msvc` 目标默认使用动态CRT（`/MD` for release, `/MDd` for debug）。
- 这是Rust团队的选择，因为这样可以减小基础可执行文件大小，并保持与Windows系统组件的兼容性。

### 3. 如果你选择MT，需要做两件事

#### 3.1 确保OpenSSL库是静态链接版本
你的OpenSSL目录中，`MT` 和 `MTd` 子目录包含的是静态链接CRT的OpenSSL库（通常是`libcrypto_static.lib`和`libssl_static.lib`）。你需要确认这些文件存在。

#### 3.2 配置Rust启用静态CRT链接
在项目的构建配置中（`.cargo/config.toml`），添加以下内容以告诉Rust使用静态CRT：

```toml
[target.x86_64-pc-windows-msvc]
rustflags = ["-C", "target-feature=+crt-static"]
```

同时，你需要将`OPENSSL_LIB_DIR`指向正确的MT目录：

```cmd
set OPENSSL_LIB_DIR=D:\OpenSSL-Win64\lib\VC\x64\MT
set OPENSSL_INCLUDE_DIR=D:\OpenSSL-Win64\include
cargo build --release
```

如果你在Debug下也想用静态CRT，则将`MT`换成`MTd`，并确保rustflags同样设置。

#### 3.3 可能的链接问题
- 如果OpenSSL库是静态编译的（即`.lib`文件本身就包含了所有代码），并且你设置了`crt-static`，那么最终可执行文件将包含CRT和OpenSSL，无需额外DLL。
- 但请注意，某些Windows API函数可能仍然需要动态链接（例如涉及UCRT的部分），但MSVC工具链会处理好这些细节。

### 4. 什么时候MT更适合？
- 你需要发布一个**单文件exe**，不想分发任何DLL。
- 你的应用运行在**受限环境**（如某些Windows PE或定制系统），可能缺少CRT DLL。
- 你希望**极致优化**某些性能关键部分，减少DLL加载开销（但实际收益通常很小）。

### 5. 什么时候坚持用MD更好？
- 绝大多数桌面应用（尤其使用Tauri这类框架）最终会打包成安装程序或便携版，附带必要的DLL是很常见的，动态CRT并不是负担。
- 如果你使用其他动态链接的库（如某些系统库），它们可能依赖动态CRT，混合静态/动态CRT可能导致问题。
- 开发调试时，动态CRT允许你直接使用系统提供的调试版CRT，更方便。

下面是一套 **内网 C/S 系统使用 mTLS（双向 TLS）进行客户端认证的完整工程方案**。这个方案在很多 **工业软件、金融内网系统、微服务系统**中使用，因为它同时解决：

* 通信加密
* 客户端身份认证
* 防止伪造客户端
* 不依赖公网 CA
* 运维可控

我会从 **PKI 结构 → 证书生成 → 通信流程 → Rust 实现 → 证书管理 → 授权体系 → 运维策略** 完整讲清楚。

---

# 一、什么是 mTLS

普通 TLS：

```
Client  ->  Server
验证服务器证书
```

客户端只确认：

```
服务器是真的
```

但服务器不知道：

```
客户端是谁
```

---

**mTLS（Mutual TLS）**

```
Client  <->  Server
双方互相验证证书
```

通信结构：

```
Client Certificate
Client Private Key
       │
       │ TLS
       │
Server Certificate
Server Private Key
```

验证过程：

```
客户端验证 server.crt
服务器验证 client.crt
```

因此：

```
没有证书 = 无法连接
```

这就天然实现了 **客户端身份认证**。

---

# 二、PKI 证书体系设计

推荐的结构：

```
Root CA
   │
   ├─ Server Certificate
   │
   └─ Client Certificates
```

证书体系：

```
ca.crt
ca.key
```

服务器：

```
server.crt
server.key
```

客户端：

```
clientA.crt
clientA.key

clientB.crt
clientB.key
```

---

# 三、证书生成流程

生成 CA：

```bash
openssl genrsa -out ca.key 4096
```

使用配置文件生成证书签名请求CSR：

```bash
openssl req -new -key ca.key -out ca.csr -config ca.conf
```

生成自签名证书
```bash
openssl x509 -req -in ca.csr -signkey ca.key -out ca.crt -days 3650 -extensions req_ext -extfile ca.conf
```

---

生成服务器证书：

**conf配置文件建议与ca.conf一致**

生成 key：

```bash
openssl genrsa -out server.key 4096
```

生成 CSR：

**conf配置文件建议与ca.conf一致**
```bash
openssl req -new -key server.key -out server.csr -config server.conf
```

CA 签发：

**conf配置文件建议与ca.conf一致**
```bash
openssl x509 -req -in server.csr -CA ca.crt -CAkey ca.key -CAcreateserial -out server.crt -days 365 -extensions req_ext -extfile server.conf
```

---

生成客户端证书：



```bash
openssl genrsa -out clientA.key 4096
```

生成 CSR：

**conf配置文件建议与ca.conf一致**

```bash
openssl req -new -key ClientA.key -out ClientA.csr -config ClientA.conf
```

CA 签发：

**conf配置文件建议与ca.conf一致**
```bash
openssl x509 -req -in clientA.csr -CA ca.crt -CAkey ca.key -CAcreateserial -out clientA.crt -days 365 -extensions req_ext -extfile clientA.conf
```

客户端针对reqwest::tls
```bash
cat clientA.crt clientA.key > clientA.pem
```

---

# 四、通信流程

客户端连接：

```
Client -> Server
TLS Handshake
```

流程：

1️⃣ Server 发送证书

```
server.crt
```

客户端验证：

```
server.crt 是否由 ca.crt 签发
```

---

2️⃣ Client 发送证书

```
clientA.crt
```

服务器验证：

```
clientA.crt 是否由 ca.crt 签发
```

---

3️⃣ 验证通过

TLS 建立：

```
ECDHE
AES-GCM
```

之后所有通信：

```
加密
完整性保护
```

---

# 五、服务器识别客户端身份

服务器可以从证书中获取：

```
Subject
CommonName
SAN
```

例如：

```
CN = clientA
```

Rust 示例：

```rust
let cert = client_certificates[0];
```

提取：

```
CN
```

即可识别：

```
clientA
```

---

# 六、客户授权体系

每个客户一个证书：

```
clientA.crt
clientB.crt
clientC.crt
```

服务器数据库：

```
client_id
expire_time
permission
```

证书 CN：

```
CN=clientA
```

服务器：

```
解析 CN
查询数据库
```

决定：

```
是否允许访问
```

---

# 七、吊销客户端

如果客户违规：

```
clientA.crt
```

可以：

1️⃣ 删除数据库授权

或者：

2️⃣ 吊销证书

---

简单做法：

服务器白名单：

```
allowed_clients
```

例如：

```
clientA
clientB
```

如果：

```
clientX
```

直接拒绝。

---

# 八、防止客户端复制

客户端证书可以绑定：

```
机器ID
```

生成 CSR 时：

```
CN=clientA
OU=machine123
```

服务器验证：

```
machine123
```

是否匹配。

---

# 九、证书生命周期

推荐：

```
服务器证书：3年
客户端证书：1年
```

到期：

```
重新签发
```

---

# 十、部署架构

生产环境推荐：

```
Root CA（离线）
     │
Intermediate CA
     │
签发 Server / Client
```

这样：

```
Root 永不接触服务器
```

更安全。

---

# 十一、mTLS 的优势

相比 AES 内置方案：

| 方案     | 安全    |
| ------ | ----- |
| AES硬编码 | ★     |
| 自定义协议  | ★★    |
| TLS    | ★★★★  |
| mTLS   | ★★★★★ |

优势：

```
防抓包
防伪造客户端
自动密钥交换
成熟协议
```

---

# 十二、推荐最终架构

完整方案：

```
mTLS
+
License
+
机器绑定
```

系统结构：

```
Client
  │
  │ mTLS
  │
Server
```

客户端：

```
client.crt
client.key
ca.crt
```

服务器：

```
server.crt
server.key
ca.crt
```

---
