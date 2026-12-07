use regex::Regex; 

enum Point {
    Raw(i32, i32), 
    Between(&'static Point, &'static Point),
    Offset(i32, i32, &'static Point),
}

enum Unknown {
    Raw(String, i32, i32), 
    Between(String, String, String),
    Offset(String, i32, i32, String),
}

fn parse(input: &str) -> bool {

    let raw = Regex::new(r"^(.*) is at (.*),(.*)$").expect("VALID");
    let between = Regex::new(r"^(.*) is between (.*) and (.*)$").expect("VALID");
    let offset = Regex::new(r"^(.*) is +?(-?.*),+?(-?\d*) from (.*)$").expect("VALID");

    let _all_points = input.lines().map(|line| {
        println!("{}", line);
        if let Some(cap )= raw.captures(line) {

            dbg!(&cap);
            Unknown ::Raw(
                cap.get(1).unwrap().as_str().to_string(),
                cap.get(2).unwrap().as_str().parse().unwrap(),
                cap.get(3).unwrap().as_str().parse().unwrap()
            )
             
        } else if let Some(cap )= between.captures(line) {
        println!("between {line}");
            dbg!(&cap);
            Unknown ::Between(
                cap.get(1).unwrap().as_str().to_string(),
                cap.get(2).unwrap().as_str().to_string(),
                cap.get(3).unwrap().as_str().to_string(),
            )

        } else if let Some(cap )= offset.captures(line) {
        println!("offset {line}");
            dbg!(&cap);
            Unknown ::Offset(
                cap.get(1).unwrap().as_str().to_string(),
                cap.get(2).unwrap().as_str().parse().unwrap(),
                cap.get(3).unwrap().as_str().parse().unwrap(),
                cap.get(4).unwrap().as_str().to_string(),
            )
        } else {
            panic!("Issue with {}", line);
        }
    }).collect::<Vec<_>>();
    true
    
}



#[cfg(test)]
mod test {
    use super::*;
    #[test]
    fn name() {
        let input = "TWVW is at 12396,15670
JQFWQB is at 12650,10700
TS is between MTCC and BJ
JWS is between PGMSJN and CSKMM
FMB is at 12369,16581
HGGDVW is +19,-384 from FPHVKR
NNNBJ is between SDQ and CN";
        assert!(parse(input));

        
    }
}
