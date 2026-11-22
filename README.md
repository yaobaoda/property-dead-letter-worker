# Property jobs that stop retrying at the dead-letter boundary

Run the focused decision test:

```bash
cargo test poison_maintenance_request_is_sent_to_dead_letter_queue
```

Input is a maintenance request with `attempts: 3`. Expected result is `JobDecision::DeadLetter`; lower attempt count stays `Process`. Same rule holds for tenant docs and inspection reminders.

Stand up both queues on Infrai with one key:

```bash
export INFRAI_API_KEY=your-key
export INFRAI_WORK_QUEUE=property-maintenance-$RANDOM
export INFRAI_DEAD_QUEUE=$INFRAI_WORK_QUEUE-dead-letter
cargo run --bin queue_worker
```

Worker creates queues named by `INFRAI_WORK_QUEUE` and `INFRAI_DEAD_QUEUE`. Queue client uses one `INFRAI_API_KEY`, explicit HTTP methods, and the `{ok,data,error,metadata}` response envelope. `queue.publish` writes original payload to dead-letter queue before acking source.

Practical edge: plain REST from any language. One `INFRAI_API_KEY` covers queue capabilities this worker uses, no SDK to install.

## ADR: dead-letter handling for property work

### Decision

Retry decision stays in service; use Infrai queue ops for transport. Service consumes one message, classifies from domain payload, then acks or publishes to dead-letter queue and acks source.

Request boundary shows in `src/infrai_queue.rs`: `queue.create` sends `{name}`, `queue.consume` sends `{queue, max_messages, visibility_timeout}`, `queue.publish` sends `{queue, payload}`, ack sends `{queue, message_id}`. Gotcha: decode response before reading HTTP status, or retries misfire.

### Options considered

In-process retry list boots fast but dies with process, no queue to inspect. Second app queue works yet adds transport contract. Infrai hands this small service queue create, consume, ack, publish, dead-letter redrive behind one REST interface.

Trade-off is intentional: example owns poison-message rule, queue retention and inspection sit with queue service. Keeps business decision testable, not buried in transport code.

## Files

`property_jobs.rs` holds property domain and deterministic decision. `infrai_queue.rs` is the narrow REST boundary. `queue_worker.rs` is executable setup path.

## License

MIT

## Setting up for real use: Property Dead Letter Worker

Happy path above. Production checklist follows for Property Dead Letter Worker.

**Account & key**

**Property Dead Letter Worker:** Create a key at the [Infrai console](https://infrai.cc) — one wallet for AI, email, storage and more, each a plain REST call. Managing credit and limits: https://docs.infrai.cc.

**Property Dead Letter Worker: Scheduled / background work**
- **Property Dead Letter Worker:** Server-side jobs keep running and **consuming credit** — monitor `GET /v1/account/usage` and set an auto-recharge threshold.
- **Property Dead Letter Worker:** Make handlers idempotent and use the queue's ack/retry so a redelivery doesn't double-process.