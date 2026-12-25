# Is a new service worth the operational cost?

[Six k6 samples](paired.json) · [Read cutover drill](cutover.json) · [Original performance question](https://github.com/nhkhangit/geometal-adr-vault/issues/4)

An engineer reading an article by slug should get the correct document even as the catalog grows. First try a cheaper change inside the existing boundary. The adapter now maintains an index from slug to position in the ordered list. One lock protects both structures and rejects concurrent publication of the same slug.

## Run on Linux

Start with a full clone, Python 3.11+, Rust stable and k6 1.3.0 on PATH. From the repository root use a normal Python interpreter with assertions enabled.

```sh
python3 bench/run.py --out /tmp/paired.json
python3 bench/cutover.py --out /tmp/cutover.json
```

For the shorter CI gate, run `python3 bench/run.py --quick` and then the cutover. The harness owns its servers and binds to ephemeral loopback ports. The full comparison needs [the original adapter](https://github.com/nhkhangit/rust-modular-ddd-blueprint/blob/f8b32cd998007cc383050412693f5b38338ab7af/crates/mod-catalog/src/infrastructure/in_memory_repo.rs) in Git history. Only that file changes between the release builds. Separate build directories prevent Cargo from reusing the wrong executable.

## Measured on 25 December 2026

Linux x86-64, eight logical CPUs available, Rust 1.101.0 and four Tokio workers. Each fresh process receives 10,000 publications in addition to the two examples, followed by 400 warm-up reads. Eight virtual users traverse a deterministic permutation of the new slugs for 20 seconds, without a pause between requests. k6 and Axum share the host. Each pair runs in sequence, reversing the order in the middle pair.

| Median of three runs per adapter | Linear scan | Slug index |
| --- | ---: | ---: |
| Successful requests/s | 8,491.1 | 11,465.1 |
| p50 / p95 / p99 in ms | 0.563 / 1.784 / 2.899 | 0.358 / 1.234 / 2.562 |
| HTTP errors / wrong articles across all runs | 0 / 0 | 0 / 0 |
| CPU time per request in µs | 200.01 | 84.25 |
| Server CPU cores used | 1.67 | 0.95 |
| Peak server RSS in KiB | 6,836 | 7,716 |

The index raised median throughput by 35% for 880 KiB of additional median peak RSS. Pair one also shows a **higher** p99 with the index. Use the raw runs to inspect variance. k6 measures HTTP duration, excluding connection setup. The Linux process counters cover CPU during k6 and peak resident memory since process launch, including seeding. The smoke gate requires p95 below 20 ms, p99 below 50 ms, zero HTTP or content errors and peak RSS below 64 MiB. These are lab acceptance thresholds. A shared host, closed-loop clients, memory storage and short samples limit extrapolation to traffic over a network.

## Keep one writer through the read split

```mermaid
sequenceDiagram
    participant C as Read router
    participant W as Original writer
    participant R as Candidate reader
    W->>R: Copy 200 publications via harness
    C->>W: Compare ordered snapshots
    C->>C: Block promotion with 20 unpublished changes
    W->>R: Replay 20 rows during a write pause
    C->>R: Route 10% then 100% of reads
    R--xC: Process stops
    C->>W: Retry read and reset share to zero
    W->>R: Rebuild fresh reader with 221 rows
```

The [driver](cutover.py) uses two independent Axum processes with the same API and a client-side router. It compares every row before moving traffic, validates 20 of 200 canary reads on the candidate, then routes all 220 test reads to it. A deliberate kill triggered one fallback. The first successful read completed 2.336 ms after the kill started. The writer accepted another entry. All 221 subsequent reads matched and a fresh process reconstructed them. The two built-in seed entries already existed in each process.

Keep writes on the original side until there is durable change capture, a recovery test that loses the writer, and a separate write-fencing decision. The exercise assumes an append-only catalog, one coordinator and a pause in writes during promotion. It models read routing on one machine. Revisit service extraction when the catalog needs independent releases or fault isolation and the owning team can operate the new recovery path.

## Thực hành tiếng Việt

Hãy tăng số bản ghi rồi chạy lại hai lệnh trên. So sánh chi phí CPU, bộ nhớ và độ trễ đuôi của từng cặp. Để thử điều kiện chuyển dịch vụ, thêm một bài vào bên ghi sau khi đồng bộ. Hàm `promote` phải giữ toàn bộ lượt đọc ở hệ thống cũ cho đến khi hai danh sách khớp. Khi tiến trình đọc dừng, kiểm tra cả kết quả trả về cho người dùng và khả năng dựng lại bản sao.
