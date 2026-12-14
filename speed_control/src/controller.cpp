#include"rclcpp/rclcpp.hpp"
#include "std_msgs/msg/float64.hpp"
class Controller:public rclcpp::Node
{
private:
    rclcpp::TimerBase::SharedPtr timer_;
    double speed_=0.0;
    rclcpp::Publisher<std_msgs::msg::Float64>::SharedPtr pub_;
    std_msgs::msg::Float64 msg_;
    void PubCallBack(){
        RCLCPP_INFO(this->get_logger(),"发送速度：%f",this->GetSpeed());
        msg_.data=speed_;
        pub_->publish(msg_);
    }
    double GetSpeed(){return this->speed_;}
public:
    Controller(std::string name):Node(name){
        RCLCPP_INFO(this->get_logger(),"控制节点已启动");
        pub_=this->create_publisher<std_msgs::msg::Float64>("/current_speed",10);
        timer_=this->create_wall_timer(
            std::chrono::seconds(1),
            [this](){
                Controller::PubCallBack();
            }
        );
    };
};

int main(int argc,char** argv){
    rclcpp::init(argc,argv);
    auto node=std::make_shared<Controller>("test");
    rclcpp::spin(node);
    rclcpp::shutdown();
    return 0;
};