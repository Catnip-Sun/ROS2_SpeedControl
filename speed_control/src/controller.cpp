#include"rclcpp/rclcpp.hpp"
#include "std_msgs/msg/float64.hpp"
#include "interfaces/srv/change_speed.hpp"
class Controller:public rclcpp::Node
{
private:
    rclcpp::TimerBase::SharedPtr timer_;
    double speed_=0.0;
    rclcpp::Publisher<std_msgs::msg::Float64>::SharedPtr pub_;
    std_msgs::msg::Float64 msg_;
    rclcpp::Service<interfaces::srv::ChangeSpeed>::SharedPtr srv_;
    void PubCallBack(){
        RCLCPP_INFO(this->get_logger(),"发送速度：%f",this->speed_);
        msg_.data=speed_;
        pub_->publish(msg_);
    }
public:
    Controller(std::string name):Node(name){
        this->declare_parameter<double>("max_speed_",100.0);
        RCLCPP_INFO(this->get_logger(),"控制节点已启动");
        pub_=this->create_publisher<std_msgs::msg::Float64>("/current_speed",10);
        timer_=this->create_wall_timer(
            std::chrono::seconds(1),
            [this](){this->PubCallBack();}
        );
        srv_=this->create_service<interfaces::srv::ChangeSpeed>(
            "/set_speed",
            [this](const interfaces::srv::ChangeSpeed::Request::SharedPtr req,
            interfaces::srv::ChangeSpeed::Response::SharedPtr res){
                double max_speed=this->get_parameter("max_speed_").as_double();
                 if (req->target <= max_speed && req->target >= -max_speed) {
                    speed_ = req->target;
                    res->success = true;
                    RCLCPP_INFO(this->get_logger(), "调整速度至: %f", req->target);
                } else {
                    res->success = false;
                    RCLCPP_ERROR(this->get_logger(), "超出安全范围: %f", req->target);
                }
            });
    };
};

int main(int argc,char** argv){
    rclcpp::init(argc,argv);
    auto node=std::make_shared<Controller>("controller");
    rclcpp::spin(node);
    rclcpp::shutdown();
    return 0;
};