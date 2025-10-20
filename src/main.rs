use i2cdev::core::*;
use i2cdev::linux::LinuxI2CDevice;
use std::thread::sleep;
use std::time::Duration;

const ARM_I2C_ADDR: u16 = 0x15;
const RGB_REG: u8 = 0x02;

struct ArmDevice {
    i2c: LinuxI2CDevice,
}

impl ArmDevice {
    fn new(bus_path: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let i2c = LinuxI2CDevice::new(bus_path, ARM_I2C_ADDR)?;
        Ok(Self { i2c })
    }

    // Set RGB LED color: red, green, blue (0-255 each)
    fn arm_rgb_set(&mut self, red: u8, green: u8, blue: u8) -> Result<(), Box<dyn std::error::Error>> {
        let data = [RGB_REG, red, green, blue];
        self.i2c.write(&data)?;
        Ok(())
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Yaboom RGB Control - Rust Version");
    
    let mut arm = ArmDevice::new("/dev/i2c-1")?;
    
    println!("Starting RGB cycle. Press Ctrl+C to stop.");
    
    loop {
        // Red
        arm.arm_rgb_set(50, 0, 0)?;
        println!("RGB: RED");
        sleep(Duration::from_millis(500));
        
        // Green
        arm.arm_rgb_set(0, 50, 0)?;
        println!("RGB: GREEN");
        sleep(Duration::from_millis(500));
        
        // Blue
        arm.arm_rgb_set(0, 0, 50)?;
        println!("RGB: BLUE");
        sleep(Duration::from_millis(500));
    }
}