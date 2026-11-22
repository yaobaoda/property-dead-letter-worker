use std::env;

use property_dead_letter::{decide_job, infrai_queue::QueueClient, property_jobs::{parse_job, JobDecision}, run_async};

async fn worker_once(client: &QueueClient, work_queue: &str, dead_queue: &str, payload: &str, message_id: &str) -> Result<JobDecision, String> {
    let job = parse_job(payload)?;
    match decide_job(&job) {
        JobDecision::Process => { client.ack(work_queue, message_id).await.map_err(|e| format!("ack: {e:?}"))?; Ok(JobDecision::Process) }
        JobDecision::DeadLetter => { client.publish(dead_queue, payload).await.map_err(|e| format!("dead letter publish: {e:?}"))?; client.ack(work_queue, message_id).await.map_err(|e| format!("ack: {e:?}"))?; Ok(JobDecision::DeadLetter) }
    }
}

fn main() {
    let client = QueueClient::from_env().expect("INFRAI_API_KEY is required");
    let work_queue = env::var("INFRAI_WORK_QUEUE").expect("INFRAI_WORK_QUEUE is required");
    let dead_queue = env::var("INFRAI_DEAD_QUEUE").expect("INFRAI_DEAD_QUEUE is required");
    run_async(async {
        client.create_queue(&work_queue).await.expect("create work queue");
        client.create_queue(&dead_queue).await.expect("create dead-letter queue");
        println!("queues ready: {work_queue}, {dead_queue}");
        println!("publish property jobs, then call worker_once from your service loop");
    });
}
