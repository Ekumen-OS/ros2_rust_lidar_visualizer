use rclrs::{Context, CreateBasicExecutor, MandatoryParameter, RclrsErrorFilter, SpinOptions};
use rerun as rr;
use rerun::web_viewer::{serve_web_viewer, WebViewerConfig};
use ros_env::sensor_msgs::msg::PointCloud2;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize ROS 2 context, executor, and node.
    let context = Context::default_from_env()?;
    let mut executor = context.create_basic_executor();
    let node = executor.create_node("point_cloud_listener")?;

    // Declare ROS 2 parameters with default fallback values
    let grpc_port_param: MandatoryParameter<i64> = node
        .declare_parameter("grpc_port")
        .default(9876)
        .mandatory()?;

    let http_web_port_param: MandatoryParameter<i64> = node
        .declare_parameter("http_web_port")
        .default(9090)
        .mandatory()?;

    // Read parameter values
    let grpc_port = grpc_port_param.get() as u16;
    let http_web_port = http_web_port_param.get() as u16;

    // Initialize Rerun gRPC and Web Viewer with parameter values
    let rec = rr::RecordingStreamBuilder::new("lidar_visualizer").serve_grpc_opts(
        "127.0.0.1",
        grpc_port,
        Default::default(),
    )?;

    let _web_handle = serve_web_viewer(WebViewerConfig {
        connect_to: vec![format!("rerun+http://127.0.0.1:{grpc_port}/proxy")],
        open_browser: true,
        web_port: http_web_port.into(),
        ..Default::default()
    })?;
    rclrs::log_info!(
        "lidar_visualizer",
        "Rerun server running in http://localhost:{http_web_port}/?url=rerun+http://127.0.0.1:{grpc_port}/proxy"
    );

    let _subscription =
        node.create_subscription::<PointCloud2, _>("/scan/points", move |msg: PointCloud2| {
            let mut cloud = Vec::new();
            // Each point occupies `point_step` bytes in the flat data buffer.
            let point_step = msg.point_step as usize;
            let data = &msg.data;

            // Look up the byte offset of each coordinate field within a single point.
            // Defaults assume the common layout: three consecutive f32s (x at 0, y at 4, z at 8).
            let x_offset = msg
                .fields
                .iter()
                .find(|f| f.name == "x")
                .map(|f| f.offset as usize)
                .unwrap_or(0);
            let y_offset = msg
                .fields
                .iter()
                .find(|f| f.name == "y")
                .map(|f| f.offset as usize)
                .unwrap_or(4);
            let z_offset = msg
                .fields
                .iter()
                .find(|f| f.name == "z")
                .map(|f| f.offset as usize)
                .unwrap_or(8);

            // Iterate over each point in the buffer, stepping by point_step bytes.
            if point_step == 0 {
                return;
            }
            for point_data in data.chunks_exact(point_step) {
                let Some(x_bytes) = point_data.get(x_offset..x_offset.saturating_add(4)) else {
                    continue;
                };
                let Some(y_bytes) = point_data.get(y_offset..y_offset.saturating_add(4)) else {
                    continue;
                };
                let Some(z_bytes) = point_data.get(z_offset..z_offset.saturating_add(4)) else {
                    continue;
                };
                let x = f32::from_le_bytes(x_bytes.try_into().unwrap());
                let y = f32::from_le_bytes(y_bytes.try_into().unwrap());
                let z = f32::from_le_bytes(z_bytes.try_into().unwrap());
                cloud.push(rr::Vec3D::new(x, y, z));
            }

            rec.log("point_cloud", &rr::Points3D::new(cloud).with_radii([0.05]))
                .expect("Failed to log points");
        })?;

    rclrs::log_info!(
        "lidar_visualizer",
        "Waiting for messages on '/scan/points'..."
    );
    executor.spin(SpinOptions::default()).first_error()?;

    Ok(())
}
