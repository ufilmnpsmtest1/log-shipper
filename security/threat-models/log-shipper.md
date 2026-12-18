# Threat Model: Contoso Log Shipper

**Methodology:** STRIDE per element · **Version:** 1 · **Owner:** Product security, Contoso Global
**Reviewed:** 21 October 2026 · **Next review:** April 2027

## System

A Rust program on each Contoso host that reads audit events from the services' standard output and ships them to the central log store.

## Threats and mitigations

| ID | Element | STRIDE | Threat | Mitigation | Status |
| --- | --- | --- | --- | --- | --- |
| L1 | Input | Spoofing | A process on the host writes false audit events | Only the service's own output is piped in, under its account | Mitigated |
| L2 | Shipping | Tampering | Events changed on the way to the store | TLS to the store, events hash-chained there | Mitigated |
| L3 | Shipping | Repudiation | Gaps in the log go unnoticed | Sequence numbers checked at the store | Mitigated |
| L4 | Dependencies | Denial of service | time 0.1.45 (RUSTSEC-2020-0071, segfault in localtime_r) | Only get_time is called | **Open**: move to time 0.3 |
