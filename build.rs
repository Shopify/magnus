fn main() -> Result<(), Box<dyn std::error::Error>> {
    // add these here to silence warnings until rb_sys_env is updated
    println!("cargo:rustc-check-cfg=cfg(ruby_use_flonum)");
    println!("cargo:rustc-check-cfg=cfg(ruby_lt_3_0)");
    println!("cargo:rustc-check-cfg=cfg(ruby_gte_3_0)");
    println!("cargo:rustc-check-cfg=cfg(ruby_gte_3_1)");
    println!("cargo:rustc-check-cfg=cfg(ruby_lt_3_2)");
    println!("cargo:rustc-check-cfg=cfg(ruby_gte_3_2)");
    println!("cargo:rustc-check-cfg=cfg(ruby_lt_3_3)");
    println!("cargo:rustc-check-cfg=cfg(ruby_gte_3_3)");
    println!("cargo:rustc-check-cfg=cfg(ruby_lt_4_1)");
    println!("cargo:rustc-check-cfg=cfg(ruby_gte_4_1)");

    let env = rb_sys_env::activate()?;

    // rb-sys-env before 0.2.3 sets no cfgs for Ruby 4.x, and a lockfile made
    // for magnus 0.8.2 may still pin 0.2.2.
    if env.ruby_major_minor() >= (4, 1) {
        println!("cargo:rustc-cfg=ruby_gte_4_1");
    } else {
        println!("cargo:rustc-cfg=ruby_lt_4_1");
    }

    Ok(())
}
