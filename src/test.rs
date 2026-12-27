use bigdecimal::{BigDecimal, FromPrimitive};
use std::collections::HashMap;
use std::io::Write;
use text_colorizer::*;

struct TestCase {
    formula: String,
    result: BigDecimal,
}

#[test]
fn test_calc() {
    let test_cases = get_testcases();
    let mut test_success = 0;
    for (i, tc) in test_cases.iter().enumerate() {
        let mut vars: HashMap<String, BigDecimal> = HashMap::new();
        for line in tc.formula.split('\n') {
            match crate::process_form(line.replace("\r", ""), &mut vars) {
                Ok(r) => {
                    assert_eq!(r.len(), 1);
                    if (r[0].clone() - tc.result.clone()).abs()
                        < BigDecimal::from_f64(0.0001).unwrap()
                    {
                        writeln!(
                            &mut std::io::stderr(),
                            "testcase {}: {} {}",
                            i,
                            "SUCCESSED          ".green(),
                            tc.formula
                        )
                        .unwrap();
                        test_success += 1;
                    } else {
                        writeln!(
                            &mut std::io::stderr(),
                            "testcase {}: {} {} = {}, but expected {}",
                            i,
                            "CALCULATION FAILED ".red(),
                            tc.formula,
                            tc.result,
                            r[0]
                        )
                        .unwrap();
                    }
                }
                Err(_) => {
                    writeln!(
                        &mut std::io::stderr(),
                        "testcase {}: {} {}",
                        i,
                        "PARSE FAILD        ".red(),
                        tc.formula
                    )
                    .unwrap();
                }
            }
        }
    }
    writeln!(
        &mut std::io::stderr(),
        "testcase {}/{} SUCCESSED",
        test_success,
        test_cases.len(),
    )
    .unwrap();
    assert_eq!(test_success, test_cases.len());
}

#[test]
fn test_implicit_multiplication_precedence() {
    for (formula, expected) in [
        ("6/2(1+2)", 9),
        ("6/2*(1+2)", 9),
        ("6/(2(1+2))", 1),
        ("6/2(3)", 9),
        (r"12\div 3x^{2} ;x=2", 16),
    ] {
        let result = crate::process_form(formula.to_string(), &mut HashMap::new()).unwrap();
        assert_eq!(result, [BigDecimal::from(expected)], "{formula}");
    }
}

fn get_testcases() -> Vec<TestCase> {
    let mut test_cases: Vec<TestCase> = Vec::new();
    test_cases.push(TestCase {
        formula: "3+3".to_string(),
        result: BigDecimal::from_f64(6.0).unwrap(),
    });
    test_cases.push(TestCase {
        formula: "\\frac {1}{2}".to_string(),
        result: BigDecimal::from_f64(0.5).unwrap(),
    });
    test_cases.push(TestCase {
        formula: "-\\abs (-2)^{\\frac{1}{4/2}}^{6}".to_string(),
        result: BigDecimal::from_f64(-8.0).unwrap(),
    });
    test_cases
}
