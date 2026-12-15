#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};



#[link(name = "interfaces__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__interfaces__srv__ChangeSpeed_Request() -> *const std::ffi::c_void;
}

#[link(name = "interfaces__rosidl_generator_c")]
extern "C" {
    fn interfaces__srv__ChangeSpeed_Request__init(msg: *mut ChangeSpeed_Request) -> bool;
    fn interfaces__srv__ChangeSpeed_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<ChangeSpeed_Request>, size: usize) -> bool;
    fn interfaces__srv__ChangeSpeed_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<ChangeSpeed_Request>);
    fn interfaces__srv__ChangeSpeed_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<ChangeSpeed_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<ChangeSpeed_Request>) -> bool;
}

// Corresponds to interfaces__srv__ChangeSpeed_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ChangeSpeed_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub target: f64,

}



impl Default for ChangeSpeed_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !interfaces__srv__ChangeSpeed_Request__init(&mut msg as *mut _) {
        panic!("Call to interfaces__srv__ChangeSpeed_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for ChangeSpeed_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { interfaces__srv__ChangeSpeed_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { interfaces__srv__ChangeSpeed_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { interfaces__srv__ChangeSpeed_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for ChangeSpeed_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for ChangeSpeed_Request where Self: Sized {
  const TYPE_NAME: &'static str = "interfaces/srv/ChangeSpeed_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__interfaces__srv__ChangeSpeed_Request() }
  }
}


#[link(name = "interfaces__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__interfaces__srv__ChangeSpeed_Response() -> *const std::ffi::c_void;
}

#[link(name = "interfaces__rosidl_generator_c")]
extern "C" {
    fn interfaces__srv__ChangeSpeed_Response__init(msg: *mut ChangeSpeed_Response) -> bool;
    fn interfaces__srv__ChangeSpeed_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<ChangeSpeed_Response>, size: usize) -> bool;
    fn interfaces__srv__ChangeSpeed_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<ChangeSpeed_Response>);
    fn interfaces__srv__ChangeSpeed_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<ChangeSpeed_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<ChangeSpeed_Response>) -> bool;
}

// Corresponds to interfaces__srv__ChangeSpeed_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ChangeSpeed_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,

}



impl Default for ChangeSpeed_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !interfaces__srv__ChangeSpeed_Response__init(&mut msg as *mut _) {
        panic!("Call to interfaces__srv__ChangeSpeed_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for ChangeSpeed_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { interfaces__srv__ChangeSpeed_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { interfaces__srv__ChangeSpeed_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { interfaces__srv__ChangeSpeed_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for ChangeSpeed_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for ChangeSpeed_Response where Self: Sized {
  const TYPE_NAME: &'static str = "interfaces/srv/ChangeSpeed_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__interfaces__srv__ChangeSpeed_Response() }
  }
}






#[link(name = "interfaces__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__interfaces__srv__ChangeSpeed() -> *const std::ffi::c_void;
}

// Corresponds to interfaces__srv__ChangeSpeed
#[allow(missing_docs, non_camel_case_types)]
pub struct ChangeSpeed;

impl rosidl_runtime_rs::Service for ChangeSpeed {
    type Request = ChangeSpeed_Request;
    type Response = ChangeSpeed_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__interfaces__srv__ChangeSpeed() }
    }
}


