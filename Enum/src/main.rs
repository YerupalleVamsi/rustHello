// Enum

use std::env::home_dir;

fn main() {

    // enum IpAddrKind{
    //     v4,
    //     v6
    // }

    // let _four = IpAddrKind::v4;
    // let _six = IpAddrKind::v6;

    // fn route(_ip_kind: IpAddrKind){}

    // route(IpAddrKind::v4);
    // route(IpAddrKind::v6);

    // // using structs

    // struct IpAddr{
    //     kind: IpAddrKind,
    //     address: String
    // }

    // let home = IpAddr{
    //     kind: IpAddrKind::v4,
    //     address: String::from("198.1.1.0"),
    // };

    // let loopback = IpAddr{
    //     kind: IpAddrKind::v6,
    //     address: String::from("::1"),
    // };

    enum IpAddrKind{
        v4(String),
        v6(String),
    }
    
    let home =  IpAddrKind::v4(String::from("127.0.0.1"));
    let loopback =  IpAddrKind::v6(String::from("::1"));

    





}
