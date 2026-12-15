// generated from rosidl_generator_cpp/resource/idl__builder.hpp.em
// with input from interfaces:srv/ChangeSpeed.idl
// generated code does not contain a copyright notice

#ifndef INTERFACES__SRV__DETAIL__CHANGE_SPEED__BUILDER_HPP_
#define INTERFACES__SRV__DETAIL__CHANGE_SPEED__BUILDER_HPP_

#include <algorithm>
#include <utility>

#include "interfaces/srv/detail/change_speed__struct.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


namespace interfaces
{

namespace srv
{

namespace builder
{

class Init_ChangeSpeed_Request_target
{
public:
  Init_ChangeSpeed_Request_target()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  ::interfaces::srv::ChangeSpeed_Request target(::interfaces::srv::ChangeSpeed_Request::_target_type arg)
  {
    msg_.target = std::move(arg);
    return std::move(msg_);
  }

private:
  ::interfaces::srv::ChangeSpeed_Request msg_;
};

}  // namespace builder

}  // namespace srv

template<typename MessageType>
auto build();

template<>
inline
auto build<::interfaces::srv::ChangeSpeed_Request>()
{
  return interfaces::srv::builder::Init_ChangeSpeed_Request_target();
}

}  // namespace interfaces


namespace interfaces
{

namespace srv
{

namespace builder
{

class Init_ChangeSpeed_Response_success
{
public:
  Init_ChangeSpeed_Response_success()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  ::interfaces::srv::ChangeSpeed_Response success(::interfaces::srv::ChangeSpeed_Response::_success_type arg)
  {
    msg_.success = std::move(arg);
    return std::move(msg_);
  }

private:
  ::interfaces::srv::ChangeSpeed_Response msg_;
};

}  // namespace builder

}  // namespace srv

template<typename MessageType>
auto build();

template<>
inline
auto build<::interfaces::srv::ChangeSpeed_Response>()
{
  return interfaces::srv::builder::Init_ChangeSpeed_Response_success();
}

}  // namespace interfaces

#endif  // INTERFACES__SRV__DETAIL__CHANGE_SPEED__BUILDER_HPP_
