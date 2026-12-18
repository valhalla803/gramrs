/// Official Telegram Data Center (DC) endpoint table (matching Telegram Desktop).
pub struct DcEndpoint {
    pub dc_id: i32,
    pub wire_dc_id: i32,
    pub addr: &'static str,
}

pub const PROD_DCS: &[DcEndpoint] = &[
    DcEndpoint { dc_id: 1, wire_dc_id: 1, addr: "149.154.175.50:443" },
    DcEndpoint { dc_id: 2, wire_dc_id: 2, addr: "149.154.167.51:443" },
    DcEndpoint { dc_id: 3, wire_dc_id: 3, addr: "149.154.175.100:443" },
    DcEndpoint { dc_id: 4, wire_dc_id: 4, addr: "149.154.167.91:443" },
    DcEndpoint { dc_id: 5, wire_dc_id: 5, addr: "149.154.171.5:443" },
];

pub const TEST_DCS: &[DcEndpoint] = &[
    DcEndpoint { dc_id: 1, wire_dc_id: 10001, addr: "149.154.175.10:443" },
    DcEndpoint { dc_id: 2, wire_dc_id: 10002, addr: "149.154.167.40:443" },
    DcEndpoint { dc_id: 3, wire_dc_id: 10003, addr: "149.154.175.117:443" },
];

/// Resolves `(dc_id, test_mode)` into `(wire_dc_id, "ip:port")`.
/// Accepts either logical test DC IDs (1..=3) or wire test DC IDs (10001..=10003).
pub fn resolve_dc(dc_id: i32, test_mode: bool) -> Result<(i32, &'static str), String> {
    if test_mode {
        let logical = if dc_id > 10000 { dc_id - 10000 } else { dc_id };
        TEST_DCS
            .iter()
            .find(|d| d.dc_id == logical)
            .map(|d| (d.wire_dc_id, d.addr))
            .ok_or_else(|| format!("unsupported Telegram Test DC ID: {dc_id} (expected 1..=3)"))
    } else {
        PROD_DCS
            .iter()
            .find(|d| d.dc_id == dc_id)
            .map(|d| (d.wire_dc_id, d.addr))
            .ok_or_else(|| format!("unsupported Telegram Production DC ID: {dc_id} (expected 1..=5)"))
    }
}
