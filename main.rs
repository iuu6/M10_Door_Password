//! 密码生成算法演示程序
//! 
//! 这个程序展示了如何使用四种不同的密码生成算法
//! 所有时间都使用UTC+8时区（北京时间）

use password_algorithms::*;
use std::io::{self, Write};
use chrono::Datelike;

fn main() {
    println!("🔐 密码生成算法演示程序");
    println!("📅 使用UTC+8时区（北京时间）");
    println!("{}", "=".repeat(50));

    let admin_pwd = get_admin_password();
    
    loop {
        print_menu();
        
        let choice = get_user_input("请选择功能 (1-6): ");
        
        match choice.trim() {
            "1" => demo_temp_password(&admin_pwd),
            "2" => demo_times_password(&admin_pwd),
            "3" => demo_limited_password(&admin_pwd),
            "4" => demo_period_password(&admin_pwd),
            "5" => demo_verify_password(&admin_pwd),
            "6" => {
                println!("👋 再见！");
                break;
            }
            _ => println!("❌ 无效选择，请重试"),
        }
        
        println!();
    }
}

fn get_admin_password() -> String {
    loop {
        let pwd = get_user_input("🔑 请输入管理员密码（至少4位）: ");
        if pwd.len() >= 4 {
            return pwd;
        }
        println!("❌ 管理员密码至少需要4位，请重试");
    }
}

fn print_menu() {
    println!("📋 选择功能:");
    println!("1. 🕐 生成临时密码 (4秒时间窗口，有效期10分钟)");
    println!("2. 🔢 生成次数密码 (指定使用次数，有效期20小时)");
    println!("3. ⏱️  生成限时密码 (指定时长有效)");
    println!("4. 📅 生成周期密码 (指定时间段有效)");
    println!("5. 🔍 验证密码");
    println!("6. 🚪 退出");
}

fn get_user_input(prompt: &str) -> String {
    print!("{}", prompt);
    io::stdout().flush().unwrap();
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    input.trim().to_string()
}

fn demo_temp_password(admin_pwd: &str) {
    println!("\n🕐 临时密码生成");
    println!("{}", "-".repeat(30));
    
    match generate_temp_password(admin_pwd) {
        Ok((password, expire_time, message)) => {
            println!("✅ 生成成功!");
            println!("🔐 密码: {}", password);
            println!("⏰ 过期时间: {}", expire_time);
            println!("📝 说明: {}", message);
            
            // 显示当前时间窗口信息
            let (window, start, end) = TempPasswordGenerator::get_current_window_info();
            println!("🕰️  当前时间窗口: {} ({} - {})", window, start, end);
            
            // 验证密码
            if verify_temp_password(&password, admin_pwd) {
                println!("✅ 密码验证成功");
            } else {
                println!("❌ 密码验证失败");
            }
        }
        Err(e) => println!("❌ 生成失败: {}", e),
    }
}

fn demo_times_password(admin_pwd: &str) {
    println!("\n🔢 次数密码生成");
    println!("{}", "-".repeat(30));
    
    let times_str = get_user_input("请输入使用次数 (1-31): ");
    let times: u32 = match times_str.parse() {
        Ok(n) if n >= 1 && n <= 31 => n,
        _ => {
            println!("❌ 无效的次数，使用默认值5");
            5
        }
    };
    
    match generate_times_password(admin_pwd, times) {
        Ok((password, expire_time, message)) => {
            println!("✅ 生成成功!");
            println!("🔐 密码: {}", password);
            println!("⏰ 过期时间: {}", expire_time);
            println!("📝 说明: {}", message);
            
            // 显示时间窗口信息
            let (current, aligned, start, expire) = TimesPasswordGenerator::get_current_window_info();
            println!("🕰️  时间窗口信息:");
            println!("   当前窗口: {}, 对齐窗口: {}", current, aligned);
            println!("   窗口开始: {}", start);
            println!("   密码过期: {}", expire);
            
            // 验证密码
            if let Some(verified_times) = verify_times_password(&password, admin_pwd) {
                println!("✅ 密码验证成功，使用次数: {}", verified_times);
                
                if let Some((remaining, _)) = check_password_remaining_time(&password, admin_pwd) {
                    println!("⏳ 剩余有效时间: {}", remaining);
                }
            } else {
                println!("❌ 密码验证失败");
            }
        }
        Err(e) => println!("❌ 生成失败: {}", e),
    }
}

fn demo_limited_password(admin_pwd: &str) {
    println!("\n⏱️ 限时密码生成");
    println!("{}", "-".repeat(30));
    
    let hours_str = get_user_input("请输入小时数 (0-127): ");
    let hours: u32 = match hours_str.parse() {
        Ok(n) if n <= 127 => n,
        _ => {
            println!("❌ 无效的小时数，使用默认值2");
            2
        }
    };
    
    let minutes_str = get_user_input("请输入分钟数 (0或30): ");
    let minutes: u32 = match minutes_str.parse() {
        Ok(30) => 30,
        Ok(0) => 0,
        _ => {
            println!("❌ 无效的分钟数，使用默认值0");
            0
        }
    };
    
    match generate_limited_password(admin_pwd, hours, minutes) {
        Ok((password, expire_time, message)) => {
            println!("✅ 生成成功!");
            println!("🔐 密码: {}", password);
            println!("⏰ 过期时间: {}", expire_time);
            println!("📝 说明: {}", message);
            
            // 显示时间窗口信息
            let (window, start, end) = LimitedPasswordGenerator::get_current_window_info();
            println!("🕰️  当前30分钟窗口: {} ({} - {})", window, start, end);
            
            // 验证密码
            if let Some((verified_hours, verified_minutes)) = verify_limited_password(&password, admin_pwd) {
                println!("✅ 密码验证成功，时长: {}小时{}分钟", verified_hours, verified_minutes);
                
                if let Some((remaining, _, _)) = check_limited_password_remaining_time(&password, admin_pwd) {
                    println!("⏳ 剩余有效时间: {}", remaining);
                }
            } else {
                println!("❌ 密码验证失败");
            }
        }
        Err(e) => println!("❌ 生成失败: {}", e),
    }
}

fn demo_period_password(admin_pwd: &str) {
    println!("\n📅 周期密码生成");
    println!("{}", "-".repeat(30));
    
    println!("请输入结束时间:");
    let year_str = get_user_input("年份 (例: 2024): ");
    let year: u32 = year_str.parse().unwrap_or(2024);
    
    let month_str = get_user_input("月份 (1-12): ");
    let month: u32 = match month_str.parse() {
        Ok(n) if n >= 1 && n <= 12 => n,
        _ => {
            println!("❌ 无效的月份，使用当前月份");
            chrono::Utc::now().month()
        }
    };
    
    let day_str = get_user_input("日期 (1-31): ");
    let day: u32 = match day_str.parse() {
        Ok(n) if n >= 1 && n <= 31 => n,
        _ => {
            println!("❌ 无效的日期，使用明天");
            chrono::Utc::now().day() + 1
        }
    };
    
    let hour_str = get_user_input("小时 (0-23): ");
    let hour: u32 = match hour_str.parse() {
        Ok(n) if n <= 23 => n,
        _ => {
            println!("❌ 无效的小时，使用18");
            18
        }
    };
    
    match generate_period_password(admin_pwd, year, month, day, hour) {
        Ok((password, expire_time, message)) => {
            println!("✅ 生成成功!");
            println!("🔐 密码: {}", password);
            println!("⏰ 过期时间: {}", expire_time);
            println!("📝 说明: {}", message);
            
            // 验证密码
            if let Some(verified_expire_time) = verify_period_password(&password, admin_pwd) {
                println!("✅ 密码验证成功，过期时间: {}", verified_expire_time);
                
                if let Some((remaining, _)) = check_period_password_remaining_time(&password, admin_pwd) {
                    println!("⏳ 剩余有效时间: {}", remaining);
                }
            } else {
                println!("❌ 密码验证失败");
            }
        }
        Err(e) => println!("❌ 生成失败: {}", e),
    }
    
    // 演示字符串格式生成
    println!("\n📝 也可以使用字符串格式生成:");
    let datetime_str = format!("{:04}-{:02}-{:02} {:02}:00:00", year, month, day, hour);
    match generate_period_password_from_string(admin_pwd, &datetime_str) {
        Ok((password, expire_time, _)) => {
            println!("🔐 字符串格式生成的密码: {}", password);
            println!("⏰ 过期时间: {}", expire_time);
        }
        Err(e) => println!("❌ 字符串格式生成失败: {}", e),
    }
}

fn demo_verify_password(admin_pwd: &str) {
    println!("\n🔍 密码验证");
    println!("{}", "-".repeat(30));
    
    let password = get_user_input("请输入要验证的密码: ");
    
    // 使用统一生成器验证密码
    let generator = UnifiedPasswordGenerator::new();
    
    match generator.verify(&password, admin_pwd) {
        Some(password_type) => {
            println!("✅ 密码验证成功!");
            println!("🏷️  密码类型: {:?}", password_type);
            
            // 获取剩余时间
            if let Some(remaining) = generator.get_remaining_time(&password, admin_pwd) {
                println!("⏳ 剩余有效时间: {}", remaining);
            }
        }
        None => {
            println!("❌ 密码验证失败");
        }
    }
    
    // 详细验证所有类型（无论主验证是否成功）
    println!("\n🔍 详细验证结果:");
    
    // 1. 临时密码验证
    let temp_gen = TempPasswordGenerator::new();
    if temp_gen.verify(&password, admin_pwd, 150) {
        println!("  ✅ 临时密码验证通过");
        if let Some(remaining_ms) = temp_gen.check_remaining_time(&password, admin_pwd) {
            let remaining_minutes = remaining_ms / (1000 * 60);
            let remaining_seconds = (remaining_ms % (1000 * 60)) / 1000;
            println!("    📊 剩余时间: {}分{}秒", remaining_minutes, remaining_seconds);
        }
        let (window, start, end) = TempPasswordGenerator::get_current_window_info();
        println!("    🕰️  当前时间窗口: {} ({} - {})", window, start, end);
    } else {
        println!("  ❌ 临时密码验证失败");
        println!("    📝 说明: 基于4秒时间窗口，有效期10分钟");
    }
    
    // 2. 次数密码验证
    let times_gen = TimesPasswordGenerator::new();
    if let Some(times) = times_gen.verify(&password, admin_pwd, 0, 5) {
        println!("  ✅ 次数密码验证通过，可使用{}次", times);
        if let Some((remaining_ms, _)) = times_gen.check_remaining_time(&password, admin_pwd) {
            let remaining_hours = remaining_ms / (1000 * 60 * 60);
            let remaining_minutes = (remaining_ms % (1000 * 60 * 60)) / (1000 * 60);
            println!("    📊 剩余时间: {}小时{}分钟", remaining_hours, remaining_minutes);
        }
        let (current, aligned, start, expire) = TimesPasswordGenerator::get_current_window_info();
        println!("    🕰️  时间窗口: 当前={}, 对齐={}", current, aligned);
        println!("    📅 窗口开始: {}", start);
        println!("    ⏰ 密码过期: {}", expire);
    } else {
        println!("  ❌ 次数密码验证失败");
        println!("    📝 说明: 可使用1-31次，有效期20小时");
    }
    
    // 3. 限时密码验证
    let limited_gen = LimitedPasswordGenerator::new();
    if let Some((hours, minutes)) = limited_gen.verify(&password, admin_pwd, 5) {
        println!("  ✅ 限时密码验证通过，时长{}小时{}分钟", hours, minutes);
        if let Some((remaining_ms, _, _)) = limited_gen.check_remaining_time(&password, admin_pwd) {
            let remaining_hours = remaining_ms / (1000 * 60 * 60);
            let remaining_minutes = (remaining_ms % (1000 * 60 * 60)) / (1000 * 60);
            println!("    📊 剩余时间: {}小时{}分钟", remaining_hours, remaining_minutes);
        }
        let (window, start, end) = LimitedPasswordGenerator::get_current_window_info();
        println!("    🕰️  当前30分钟窗口: {} ({} - {})", window, start, end);
    } else {
        println!("  ❌ 限时密码验证失败");
        println!("    📝 说明: 指定时长有效，基于30分钟时间窗口");
    }
    
    // 4. 周期密码验证
    let period_gen = PeriodPasswordGenerator::new();
    if let Some(expire_time) = period_gen.verify(&password, admin_pwd, 2) {
        println!("  ✅ 周期密码验证通过");
        println!("    ⏰ 过期时间: {}", expire_time);
        if let Some((remaining_ms, _)) = period_gen.check_remaining_time(&password, admin_pwd) {
            let remaining_hours = remaining_ms / (1000 * 60 * 60);
            let remaining_minutes = (remaining_ms % (1000 * 60 * 60)) / (1000 * 60);
            println!("    📊 剩余时间: {}小时{}分钟", remaining_hours, remaining_minutes);
        }
    } else {
        println!("  ❌ 周期密码验证失败");
        println!("    📝 说明: 指定时间段有效，精确到小时");
    }
    
    // 显示可能的失败原因
    if generator.verify(&password, admin_pwd).is_none() {
        println!("\n❓ 可能的失败原因:");
        println!("  • 密码格式不正确（应该是10位以上数字，以5开头）");
        println!("  • 管理员密码不匹配");
        println!("  • 密码已过期");
        println!("  • 密码不是由本系统生成");
        println!("  • 时间窗口不匹配（系统时间可能不同步）");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_all_algorithms() {
        let admin_pwd = "123456";
        
        // 测试所有算法
        println!("测试临时密码:");
        if let Ok((password, _, _)) = generate_temp_password(admin_pwd) {
            println!("生成成功: {}", password);
            assert!(verify_temp_password(&password, admin_pwd));
        }
        
        println!("\n测试次数密码:");
        if let Ok((password, _, _)) = generate_times_password(admin_pwd, 5) {
            println!("生成成功: {}", password);
            assert!(verify_times_password(&password, admin_pwd).is_some());
        }
        
        println!("\n测试限时密码:");
        if let Ok((password, _, _)) = generate_limited_password(admin_pwd, 2, 30) {
            println!("生成成功: {}", password);
            assert!(verify_limited_password(&password, admin_pwd).is_some());
        }
        
        println!("\n测试统一验证器:");
        let generator = UnifiedPasswordGenerator::new();
        let result = generator.generate(admin_pwd, PasswordType::Times(3)).unwrap();
        println!("统一生成器生成: {}", result.password);
        assert!(generator.verify(&result.password, admin_pwd).is_some());
    }
}