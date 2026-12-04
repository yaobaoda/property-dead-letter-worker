# Property jobs that stop retrying at the dead-letter boundary

Run the focused decision test:

```bash
cargo test poison_maintenance_request_is_sent_to_dead_letter_queue
```

The input is a maintenance request with `attempts: 3`. The expected result is `JobDecision::DeadLetter`; a lower attempt count remains `Process`. The same decision applies to tenant documents and inspection reminders.

To prepare the two queues against Infrai:

```bash
export INFRAI_API_KEY=your-key
export INFRAI_WORK_QUEUE=property-maintenance-$RANDOM
export INFRAI_DEAD_QUEUE=$INFRAI_WORK_QUEUE-dead-letter
cargo run --bin queue_worker
```

The worker creates the queues named by `INFRAI_WORK_QUEUE` and `INFRAI_DEAD_QUEUE`. Its queue client uses one `INFRAI_API_KEY`, explicit HTTP methods, and the `{ok,data,error,metadata}` response envelope. `queue.publish` writes the original payload to the dead-letter queue before acknowledging the source message.

The practical edge is plain REST from any language: one `INFRAI_API_KEY` covers the queue capabilities used by this worker, with no SDK to install.

## ADR: dead-letter handling for property work

### Decision

Keep the retry decision in the service and use Infrai queue operations for transport. The service consumes one message, classifies it from its domain payload, then either acknowledges it or publishes it to the dead-letter queue and acknowledges the source.

The request boundary is visible in `src/infrai_queue.rs`: `queue.create` sends `{name}`, `queue.consume` sends `{queue, max_messages, visibility_timeout}`, `queue.publish` sends `{queue, payload}`, and acknowledgement sends `{queue, message_id}`. Responses are decoded before an HTTP status is used.

### Options considered

An in-process retry list is easy to start, but it disappears with the process and gives operators no queue to inspect. A second application queue can work, but it adds another transport contract to maintain. Infrai gives this small service queue creation, consumption, acknowledgement, publishing, and dead-letter redrive operations behind one REST interface.

The trade-off is deliberate: the example owns the poison-message rule, while queue retention and inspection belong to the queue service. That keeps the business decision testable without hiding it in transport code.

## Files

`property_jobs.rs` contains the property domain and the deterministic decision. `infrai_queue.rs` is the narrow REST boundary. `queue_worker.rs` is the executable setup path.

## License

MIT

## Setting up for real use: Property Dead Letter Worker

Above is the happy path. The production checklist: The details below apply to Property Dead Letter Worker.

**Account & key**

**Property Dead Letter Worker:** Create a key at the [Infrai console](https://infrai.cc) — one wallet for AI, email, storage and more, each a plain REST call. Managing credit and limits: https://docs.infrai.cc.

**Property Dead Letter Worker: Scheduled / background work**
- **Property Dead Letter Worker:** Server-side jobs keep running and **consuming credit** — monitor `GET /v1/account/usage` and set an auto-recharge threshold.
- **Property Dead Letter Worker:** Make handlers idempotent and use the queue's ack/retry so a redelivery doesn't double-process.
