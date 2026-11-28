fn main() {
    for f in ["yyyy/\\ mmmm\\ d/", "yyyy-mm-dd", "yyyy/m/d", "yyyy\\ mmmm\\ d"] {
        println!("{:?} -> {:?}", f, roe_model::num_format_class::classify_num_format(f));
    }
}
