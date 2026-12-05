struct BrowserHistory {
    pub stack: Vec<String>,
    pub forwardables: Vec<String>,
}

impl BrowserHistory {
    fn new(homepage: String) -> Self {
        Self {
            stack: vec![homepage],
            forwardables: vec![],
        }
    }

    fn visit(&mut self, url: String) {
        println!("visit");
        self.stack.push(url);
        self.forwardables = vec![];
    }

    fn back(&mut self, steps: i32) -> String {
        assert!(steps > 0);
        println!("back {}x", steps);
        let n = self.stack.len();
        let steps = steps.min(n as i32) as usize;

        for _ in 0..steps - usize::from(steps == n) {
            self.forwardables
                .push(self.stack.pop().unwrap().to_string());
        }
        self.stack.last().unwrap().to_string()
    }

    fn forward(&mut self, steps: i32) -> String {
        assert!(steps > 0);
        println!("forward {}x", steps);
        let n = self.forwardables.len();
        let steps = steps.min(n as i32) as usize;
        if steps > 0 {
            for _ in 0..steps {
                self.stack
                    .push(self.forwardables.pop().unwrap().to_string());
            }
        }
        self.stack.last().unwrap().to_string()
    }
}

fn design_browser_history() {}
fn main() {}

#[test]
fn test_browser_history() {
    let mut obj = BrowserHistory::new("a.com".to_string());
    obj.visit("b.com".to_string());
    obj.visit("c.com".to_string());
    obj.visit("d.com".to_string());
    println!("stack={:?}", obj.stack);

    let ret_2: String = obj.back(1);
    println!("stack={:?}", obj.stack);
    println!("forwardables={:?}", obj.forwardables);

    let ret_3: String = obj.back(1);
    println!("stack={:?}", obj.stack);
    println!("forwardables={:?}", obj.forwardables);

    let ret_4: String = obj.forward(1);
    println!("stack={:?}", obj.stack);
    println!("forwardables={:?}", obj.forwardables);

    obj.visit("e.com".to_string());
    println!("stack={:?}", obj.stack);
    println!("forwardables={:?}", obj.forwardables);

    let ret_5: String = obj.forward(2);
    println!("stack={:?}", obj.stack);
    println!("forwardables={:?}", obj.forwardables);

    let ret_6: String = obj.back(2);
    println!("stack={:?}", obj.stack);
    println!("forwardables={:?}", obj.forwardables);

    let ret_7: String = obj.back(7);
    println!("stack={:?}", obj.stack);
    println!("forwardables={:?}", obj.forwardables);

    assert_eq!(ret_2, "c.com".to_string());
    assert_eq!(ret_3, "b.com".to_string());
    assert_eq!(ret_4, "c.com".to_string());
    assert_eq!(ret_5, "e.com".to_string());
    assert_eq!(ret_6, "b.com".to_string());
    assert_eq!(ret_7, "a.com".to_string());
}

#[test]
fn test_browser_history_2() {
    let mut obj = BrowserHistory::new("a.com".to_string());
    obj.visit("b.com".to_string());
    println!("stack={:?}", obj.stack);

    let ret_2: String = obj.back(7);
    println!("stack={:?}", obj.stack);
    println!("forwardables={:?}", obj.forwardables);

    let ret_3: String = obj.back(7);
    println!("stack={:?}", obj.stack);
    println!("forwardables={:?}", obj.forwardables);

    let ret_4: String = obj.forward(5);
    println!("stack={:?}", obj.stack);
    println!("forwardables={:?}", obj.forwardables);

    let ret_5: String = obj.forward(1);
    println!("stack={:?}", obj.stack);
    println!("forwardables={:?}", obj.forwardables);

    obj.visit("c.com".to_string());
    println!("stack={:?}", obj.stack);
    println!("forwardables={:?}", obj.forwardables);

    obj.visit("d.com".to_string());
    println!("stack={:?}", obj.stack);
    println!("forwardables={:?}", obj.forwardables);

    let ret_6: String = obj.back(9);
    println!("stack={:?}", obj.stack);
    println!("forwardables={:?}", obj.forwardables);

    assert_eq!(ret_2, "a.com".to_string());
    assert_eq!(ret_3, "a.com".to_string());
    assert_eq!(ret_4, "b.com".to_string());
    assert_eq!(ret_5, "b.com".to_string());
    assert_eq!(ret_6, "a.com".to_string());
}
