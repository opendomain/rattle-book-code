fn main() {
    let mut jobs = vec![String::from("report"), String::from("poster")];

    for j in &jobs {                       // &String: look
        println!("waiting: {j}");
    }
    for j in &mut jobs {                   // &mut String: change in place
        j.push_str(".pdf");
    }
    for j in jobs {                        // String: take; the vector is gone
        let owned: String = j;
        println!("printing: {owned}");
    }
    // println!("{}", jobs.len());         // error[E0382]
}
