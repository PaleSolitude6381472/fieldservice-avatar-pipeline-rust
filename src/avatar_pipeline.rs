use avatar_pipeline::{decide_dispatch, InfraiClient, WorkOrderPhoto};

fn main() {
    let photo = WorkOrderPhoto {
        work_order_id: "WO-1042".into(),
        technician_id: "tech-7".into(),
        user_id: "user-7".into(),
        filename: "arrival.jpg".into(),
        image: "photo-bytes".into(),
    };
    let client = InfraiClient::from_environment().expect("INFRAI_API_KEY is required");
    println!("{}", client.upload_request(&photo));
    println!("{}", client.smart_crop_request("upload-1"));
    println!("{}", client.resize_request("crop-1"));
    println!("{}", client.update_user_request(&photo.user_id));
    println!("{:?}", decide_dispatch(&photo, "avatar-256".into()));
}
