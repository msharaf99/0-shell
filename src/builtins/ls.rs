use std::{fs, io, path::PathBuf};

pub fn run(args: &[String]) -> io::Result<()> {
    let mut show_all = false;   // -a
    let mut classify = false;   // -F
    let mut long = false;       // -l
    let mut paths = Vec::<PathBuf>::new();

    for a in args {
        if a.starts_with('-') {
            for ch in a.chars().skip(1) {
                match ch {
                    'a' => show_all = true,
                    'F' => classify = true,
                    'l' => long = true,
                    _ => eprintln!("ls: unknown option -{}", ch),
                }
            }
        } else {
            paths.push(PathBuf::from(a));
        }
    }
    if paths.is_empty() {
        paths.push(PathBuf::from("."));
    }

    let many = paths.len() > 1;
    for (i, p) in paths.iter().enumerate() {
        match fs::metadata(p) {
            Ok(m) if m.is_dir() => {
                if many { println!("{}:", p.display()); }
                let mut entries = Vec::<(String, fs::Metadata)>::new();
                for ent in fs::read_dir(p)? {
                    if let Ok(ent) = ent {
                        let name = ent.file_name().to_string_lossy().to_string();
                        if !show_all && name.starts_with('.') { continue; }
                        let md = match ent.metadata() { Ok(x) => x, Err(_) => continue };
                        entries.push((name, md));
                    }
                }
                entries.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()));

                if long {
                    let total_blocks = entries.iter().map(|(_, md)| blocks(&md)).sum::<u64>();
                    println!("total {}", total_blocks);
                    for (name, md) in entries {
                        print_long(&name, &md);
                    }
                } else {
                    for (name, md) in entries {
                        let mut shown = name.clone();
                        if classify {
                            if md.is_dir() { shown.push('/'); }
                            else if is_exec(&md) { shown.push('*'); }
                        }
                        println!("{shown}");
                    }
                }
            }
            Ok(md) => {
                // ملف مفرد
                let name = p.file_name().unwrap_or_default().to_string_lossy().to_string();
                if long {
                    print_long(&name, &md);
                } else {
                    let mut shown = name;
                    if classify {
                        if md.is_dir() { shown.push('/'); }
                        else if is_exec(&md) { shown.push('*'); }
                    }
                    println!("{shown}");
                }
            }
            Err(e) => eprintln!("ls: {}: {}", p.display(), e),
        }

        if many && i + 1 < paths.len() { println!(); }
    }

    Ok(())
}

#[cfg(unix)]
fn is_exec(md: &fs::Metadata) -> bool {
    use std::os::unix::fs::PermissionsExt;
    md.permissions().mode() & 0o111 != 0
}
#[cfg(not(unix))]
fn is_exec(_: &fs::Metadata) -> bool { false }

#[cfg(unix)]
fn blocks(md: &fs::Metadata) -> u64 {
    use std::os::unix::fs::MetadataExt;
    md.blocks()
}
#[cfg(not(unix))]
fn blocks(_: &fs::Metadata) -> u64 { 0 }

#[cfg(unix)]
fn print_long(name: &str, md: &fs::Metadata) {
    use std::os::unix::fs::{MetadataExt, PermissionsExt};
    let mode = md.permissions().mode();
    let ftype = if md.is_dir() { 'd' } else { '-' };
    let perms = format!(
        "{}{}{}{}{}{}{}{}{}",
        bit(mode, 0o400, 'r'), bit(mode, 0o200, 'w'), bit(mode, 0o100, 'x'),
        bit(mode, 0o040, 'r'), bit(mode, 0o020, 'w'), bit(mode, 0o010, 'x'),
        bit(mode, 0o004, 'r'), bit(mode, 0o002, 'w'), bit(mode, 0o001, 'x'),
    );
    let nlink = md.nlink();
    let uid = md.uid();
    let gid = md.gid();
    let size = md.size();
    let mtime = md.mtime();
    let mtime_str = fmt_time(mtime);

    println!(
        "{}{} {:>2} {:>5} {:>5} {:>8} {} {}",
        ftype, perms, nlink, uid, gid, size, mtime_str, name
    );
}

#[cfg(not(unix))]
fn print_long(name: &str, md: &fs::Metadata) {
    // على أنظمة غير يونكس: نطبع شيء مفهوم بدون تفاصيل uid/gid/mtime الدقيقة
    let kind = if md.is_dir() { "<DIR>" } else { "     " };
    let size = md.len();
    println!("{:>5} {:>10} {}", kind, size, name);
}

#[cfg(unix)]
fn bit(mode: u32, m: u32, ch: char) -> char { if mode & m != 0 { ch } else { '-' } }

#[cfg(unix)]
fn fmt_time(secs: i64) -> String {
    use std::time::{Duration, SystemTime, UNIX_EPOCH};
    let t = UNIX_EPOCH + Duration::from_secs(secs as u64);
    let dt: chrono_like::DateTime = chrono_like::from_system_time(t);
    format!("{} {:>2} {:02}:{:02}", dt.month_short, dt.day, dt.hour, dt.min)
}

// مصغّر بدائي فقط لطباعة وقت مثل "Sep  4 11:23" دون إضافة كريت خارجي.
// هذا تقريب وليس مطابق 100% لطباعة ls الأصلية، لكنه كافٍ للمشروع.
mod chrono_like {
    use std::time::{SystemTime, UNIX_EPOCH, Duration};
    #[derive(Copy, Clone)]
    pub struct DateTime { pub month_short: &'static str, pub day: u32, pub hour: u32, pub min: u32 }
    pub fn from_system_time(t: SystemTime) -> DateTime {
        // حساب تقريبي: نفترض السنة الحالية وحساب مباشر للأيام/الساعات من epoch
        let dur = t.duration_since(UNIX_EPOCH).unwrap_or(Duration::from_secs(0)).as_secs();
        let mins = (dur / 60) % 60;
        let hours = (dur / 3600) % 24;
        // تقدير اليوم/الشهر بشكل مبسط (ليس دقيقًا لمناطق زمنية مختلفة)
        let days_total = dur / 86_400;
        let (month_short, day_in_month) = approx_month_day(days_total as u32);
        DateTime { month_short, day: day_in_month as u32, hour: hours as u32, min: mins as u32 }
    }
    fn approx_month_day(mut day_of_year: u32) -> (&'static str, u32) {
        // تقسيمات تقريبية لأيام الشهور (سنة غير كبيسة)
        const M: [(&str,u32);12] = [
            ("Jan",31),("Feb",28),("Mar",31),("Apr",30),("May",31),("Jun",30),
            ("Jul",31),("Aug",31),("Sep",30),("Oct",31),("Nov",30),("Dec",31)
        ];
        let mut m = 0;
        while m < 12 {
            if day_of_year < M[m].1 { return (M[m].0, day_of_year + 1); }
            day_of_year -= M[m].1;
            m += 1;
        }
        ("Dec", 31)
    }
}
