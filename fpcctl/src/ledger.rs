// SPDX-License-Identifier: LGPL-2.1-or-later
use std::collections::HashSet;
const PILOT: &str =
    "trial,date,cohort,presentation,condition,expected,observed,protocol_error,recovery,notes";
const SMOKE: &str = "attempt,date,plan_id,cohort,target,presentation,condition,expected,observed,protocol_error,recovery,notes";

// Both runners emit plain fields. Reject CSV extensions rather than miscount records.
pub fn summary(data: &str) -> Option<String> {
    if data.contains(['"', '\0']) {
        return None;
    }
    let mut lines = data.lines();
    let limit = match lines.next()? {
        PILOT => 30,
        SMOKE => 15,
        _ => return None,
    };
    let (
        mut genuine,
        mut matched,
        mut controls,
        mut rejected,
        mut excluded,
        mut errors,
        mut recoveries,
        mut false_accepts,
    ) = (0, 0, 0, 0, 0, 0, 0, 0);
    let mut seen = HashSet::new();
    for (i, line) in lines.enumerate() {
        let fields: Vec<_> = line.split(',').collect();
        let (attempt, id, cohort, expected, observed, error, recovery) = match fields.as_slice() {
            [n, _, c, _, _, e, o, p, r, _] if limit == 30 => (*n, "", *c, *e, *o, *p, *r),
            [n, _, id, c, _, _, _, e, o, p, r, _] if limit == 15 => (*n, *id, *c, *e, *o, *p, *r),
            _ => return None,
        };
        if attempt.parse::<usize>().ok()? != i + 1
            || !matches!(observed, "match" | "no-match" | "error")
            || error != if observed == "error" { "yes" } else { "no" }
            || !matches!(recovery, "yes" | "no")
        {
            return None;
        }
        errors += i32::from(error == "yes");
        recoveries += i32::from(recovery == "yes");
        if cohort == "excluded" {
            excluded += 1;
            continue;
        }
        match (cohort, expected) {
            ("genuine", "match") => {
                genuine += 1;
                matched += i32::from(observed == "match");
            }
            ("different-finger", "no-match") => {
                controls += 1;
                rejected += i32::from(observed == "no-match");
                false_accepts += i32::from(observed == "match");
            }
            _ => return None,
        }
        if genuine > limit || controls > limit {
            return None;
        }
        if limit == 15 {
            let number = id
                .strip_prefix(if cohort == "genuine" { 'G' } else { 'C' })?
                .parse::<u8>()
                .ok()?;
            if !(1..=15).contains(&number) || !seen.insert((cohort, number)) {
                return None;
            }
        }
    }
    Some(format!(
        "valid={}/{} excluded={excluded} genuine_matches={matched}/{genuine} different_finger_rejects={rejected}/{controls} false_accepts={false_accepts} protocol_errors={errors} recoveries={recoveries}",
        genuine + controls,
        limit * 2
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pilot_redaction() {
        let s=summary(&format!("{PILOT}\r\n1,date,genuine,x,c,match,match,no,no,PRIVATE\r\n2,date,different-finger,x,c,no-match,match,no,no,n")).unwrap();
        assert!(
            s.contains("false_accepts=1")
                && s.contains("genuine_matches=1/1")
                && !s.contains("PRIVATE")
        );
    }
    #[test]
    fn retry() {
        let s = format!(
            "{SMOKE}\n1,d,C01,excluded,t,x,c,no-match,error,yes,yes,n\n2,d,C01,different-finger,t,x,c,no-match,no-match,no,no,n"
        );
        assert_eq!(
            summary(&s).unwrap(),
            "valid=1/30 excluded=1 genuine_matches=0/0 different_finger_rejects=1/1 false_accepts=0 protocol_errors=1 recoveries=1"
        );
        assert!(
            summary(&format!(
                "{s}\n3,d,C01,different-finger,t,x,c,no-match,match,no,no,n"
            ))
            .is_none()
        );
    }
    #[test]
    fn invalid() {
        for line in [
            "bad",
            "1,d,genuine,x,c,match,unknown,no,no,n",
            "1,d,genuine,x,c,match,error,no,no,n",
            "1,d,genuine,x,c,match,match,no,no,\"private\"",
        ] {
            assert!(summary(&format!("{PILOT}\n{line}")).is_none())
        }
    }
}
