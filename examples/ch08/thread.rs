use std::sync::mpsc;
use std::thread;

fn main() {
    let (send, receive) = mpsc::channel::<Vec<u8>>();
    let worker = thread::spawn(move || {
        let mut total = 0u32;
        for job in receive {                       // owns each job it receives
            total += job.iter().map(|&p| u32::from(p)).sum::<u32>();
        }
        total
    });

    let job = vec![3, 4, 5];
    send.send(job).unwrap();                       // `job` has left this thread
    send.send(vec![10]).unwrap();
    drop(send);                                    // no more jobs: the loop ends
    println!("worker printed {} pages", worker.join().unwrap());
}
