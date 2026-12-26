# `hypershell-plugin-host-monitor` API 参考

> 路径：`plugins/external/host-monitor` · 版本：`v0.1.3` · [← 返回总览](../api-reference)

## 模块清单（Package / Module Summary）

| 模块文件 | 行数 | 职责说明 (`//!`) |
| :--- | ---: | :--- |
| `plugins/external/host-monitor/src/lib.rs` | 123 | 外置主机性能监控插件：SSH 采样 CPU/内存/磁盘/网络指标与历史曲线数据。 |

## 类型摘要（Class / Struct / Enum / Trait Summary）

| 类型 | 名称 | 定义位置 | 说明 |
| :--- | :--- | :--- | :--- |
| `struct` | **`HostMetrics`** | `lib.rs:10` | — |
| `struct` | **`HostMonitorPlugin`** | `lib.rs:114` | — |

## 字段与枚举变体（Field / Variant Summary）

### `struct HostMetrics`

| 字段 / 变体 | 类型 |
| :--- | :--- |
| `hostname` | `String` |
| `cpu_percent` | `f32` |
| `mem_used_mb` | `u64` |
| `mem_total_mb` | `u64` |
| `disk_percent` | `f32` |
| `load_avg` | `String` |
| `uptime` | `String` |
| `load1` | `f32` |
| `load5` | `f32` |
| `load15` | `f32` |
| `cpu_cores` | `u32` |
| `disk_read_kb` | `u64` |
| `disk_write_kb` | `u64` |
| `net_rx_kb` | `u64` |
| `net_tx_kb` | `u64` |

## 方法摘要（Method Summary）

| 所属类型 | 方法 | 返回值 | 作用说明 |
| :--- | :--- | :--- | :--- |
| *模块函数* | [`fetch_host_metrics`](#fetch_host_metrics) | `Result<HostMetrics>` | — |

## 方法详情（Method Detail）

### `fetch_host_metrics` {#fetch_host_metrics}

```rust
pub fn fetch_host_metrics(host: &SshHostEntry) -> Result<HostMetrics>
```

- **源码**：`lib.rs:36`

| 参数 | 类型 |
| :--- | :--- |
| `host` | `&SshHostEntry` |

- **返回值**：`Result<HostMetrics>`

---
