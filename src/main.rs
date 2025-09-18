use lazerer::*;

fn main() {
    let pat = LazerShape::Triganle.get_pattern();
    let pat2 = LazerShape::Spike.get_pattern();
    let pat3 = LazerShape::SlamEnd.get_pattern();
    let pat4 = LazerShape::End.get_pattern();

    println!("I want a triangle... here: {:#?}", pat.generate(64));
    println!("Now I want a spike... here: {:#?}", pat2.generate(16));
    println!("Lets end with a SLAM! here: {:#?}", pat3.generate_with_slam_gap(128, 1));
    println!(
        "idk why but i want a mini lazer... here: {:#?}",
        pat4.generate(32)
    );
}
