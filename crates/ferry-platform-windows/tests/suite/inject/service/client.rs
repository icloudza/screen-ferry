use ferry_platform::InputInject;
use ferry_platform_windows::WinInject;
use ferry_trust::Fingerprint;

// 在启用安全输入的测试机上，以运行后台的普通账号执行。代理只有一条管道，
// 运行前断开共享，SCREENFERRY_TEST_AUTHORIZED_PEER 填管理员已登记的测试设备指纹。
#[test]
#[ignore = "需要已安装的 Windows 安全输入服务和一台已授权的控制端"]
fn ordinary_user_can_verify_the_agent_and_bind_an_authorized_peer() {
    let authorized: Fingerprint = std::env::var("SCREENFERRY_TEST_AUTHORIZED_PEER")
        .expect("需要已授权的控制端指纹")
        .parse()
        .expect("需要完整的 SHA-256 指纹");
    let mut inject = WinInject::new();
    assert!(
        inject
            .remote_challenge(*authorized.as_bytes())
            .unwrap()
            .is_some()
    );
    assert!(inject.remote_challenge([0; 32]).is_err());
    inject.end_remote_input().unwrap();
}
