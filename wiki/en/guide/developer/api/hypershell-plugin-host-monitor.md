# `hypershell-plugin-host-monitor` API Reference

> Path: `plugins/external/host-monitor` · Version: `v0.1.3` · [← Back to Overview](../api-reference)

## Module Summary

| Module | Lines | Description (`//!`) |
| :--- | ---: | :--- |
| `plugins/external/host-monitor/src/lib.rs` | 123 | 外置主机性能监控插件：SSH 采样 CPU/内存/磁盘/网络指标与历史曲线数据。 |

## Type Summary

| Kind | Name | Source | Description |
| :--- | :--- | :--- | :--- |
| `struct` | **`HostMetrics`** | `lib.rs:10` | — |
| `struct` | **`HostMonitorPlugin`** | `lib.rs:114` | — |

## Field & Variant Summary

### `struct HostMetrics`

| Field / Variant | Type |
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

## Method Summary

| Owner | Method | Returns | Summary |
| :--- | :--- | :--- | :--- |
| *free fn* | [`fetch_host_metrics`](#fetch_host_metrics) | `Result<HostMetrics>` | — |

## Method Detail

### `fetch_host_metrics` {#fetch_host_metrics}

```rust
pub fn fetch_host_metrics(host: &SshHostEntry) -> Result<HostMetrics>
```

- **Source**: `lib.rs:36`

| Parameter | Type |
| :--- | :--- |
| `host` | `&SshHostEntry` |

- **Returns**: `Result<HostMetrics>`

---
