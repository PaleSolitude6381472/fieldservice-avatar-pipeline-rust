use std::env;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DispatchStatus {
    AwaitingFollowUp,
    ReadyForDispatch,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkOrderPhoto {
    pub work_order_id: String,
    pub technician_id: String,
    pub user_id: String,
    pub filename: String,
    pub image: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AvatarResult {
    pub work_order_id: String,
    pub avatar_image: String,
    pub status: DispatchStatus,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InfraiError {
    MissingKey,
    Envelope(String),
    Transport(String),
    RetryExhausted,
}

pub fn decide_dispatch(photo: &WorkOrderPhoto, processed_image: String) -> AvatarResult {
    AvatarResult {
        work_order_id: photo.work_order_id.clone(),
        avatar_image: processed_image,
        status: DispatchStatus::AwaitingFollowUp,
    }
}

pub async fn process_photo(photo: WorkOrderPhoto, processed_image: String) -> AvatarResult {
    decide_dispatch(&photo, processed_image)
}

pub struct InfraiClient {
    key: String,
    base_url: String,
}

impl InfraiClient {
    pub fn from_environment() -> Result<Self, InfraiError> {
        let key = env::var("INFRAI_API_KEY").map_err(|_| InfraiError::MissingKey)?;
        Ok(Self { key, base_url: "https://api.infrai.cc/v1".to_string() })
    }

    pub fn upload_request(&self, photo: &WorkOrderPhoto) -> String {
        format!("POST {} /image/upload Authorization: Bearer {} body={{file:{},filename:{}}}", self.base_url, self.key, photo.image, photo.filename)
    }

    pub fn smart_crop_request(&self, image: &str) -> String {
        format!("POST {} /image/smart_crop Authorization: Bearer {} body={{image:{},aspect:1}}", self.base_url, self.key, image)
    }

    pub fn resize_request(&self, image: &str) -> String {
        format!("POST {} /image/resize Authorization: Bearer {} body={{image:{},width:256,height:256,fit:cover,enlarge:false,format:jpeg,store:true}}", self.base_url, self.key, image)
    }

    pub fn update_user_request(&self, user_id: &str) -> String {
        format!("PATCH {} /auth/user/update/{} Authorization: Bearer {} body={{user_id:{}}}", self.base_url, user_id, self.key, user_id)
    }

    pub fn decode_envelope(&self, ok: bool, error: Option<&str>, status: u16) -> Result<(), InfraiError> {
        if !ok { return Err(InfraiError::Envelope(format!("{} ({})", error.unwrap_or("request rejected"), status))); }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uploaded_work_order_photo_enters_follow_up() {
        let photo = WorkOrderPhoto { work_order_id: "WO-1042".into(), technician_id: "tech-7".into(), user_id: "user-7".into(), filename: "arrival.jpg".into(), image: "upload-1".into() };
        let result = decide_dispatch(&photo, "avatar-256".into());
        assert_eq!(result.status, DispatchStatus::AwaitingFollowUp);
        assert_eq!(result.avatar_image, "avatar-256");
    }

    #[test]
    fn envelope_rejection_is_returned_before_status_handling() {
        let client = InfraiClient { key: "test".into(), base_url: "https://api.infrai.cc/v1".into() };
        assert!(matches!(client.decode_envelope(false, Some("request rejected"), 400), Err(InfraiError::Envelope(_))));
    }
}
