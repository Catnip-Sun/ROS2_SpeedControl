#include"rclcpp/rclcpp.hpp"
#include "std_msgs/msg/float64.hpp"
class Car:public rclcpp::Node
{
private:
    rclcpp::Subscription<std_msgs::msg::Float64>::SharedPtr sub_;
    void SubCallBack(const std_msgs::msg::Float64::SharedPtr msg){
        RCLCPP_INFO(this->get_logger(),"收到速度：%f",msg->data);
    };
public:
    Car(std::string name):Node(name){
        RCLCPP_INFO(this->get_logger(),"运动节点已启动");
        sub_=this->create_subscription<std_msgs::msg::Float64>("/current_speed",10,
        [this](const std_msgs::msg::Float64::SharedPtr msg){
            this->SubCallBack(msg);
        });
    };
};
int main(int argc,char** argv){
    rclcpp::init(argc,argv);
    auto node=std::make_shared<Car>("test");
    rclcpp::spin(node);
    rclcpp::shutdown();
    return 0;
}