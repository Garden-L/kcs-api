use kcs_api_client::{
    Client, Direction, ItemtradeRequest, NewtempertradeRequest, NitemtradeRequest,
    NnewtempertradeRequest,
};

#[test]
#[ignore = "requires a service key and calls four live APIs"]
fn calls_all_four_public_data_apis() {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    runtime.block_on(async {
        let client = Client::from_environment().unwrap();
        let mut failures = Vec::new();

        let request = ItemtradeRequest::new("2017-01").with_hs_code("0106191000");
        match client.get_itemtrade_list(&request).await {
            Ok(page) => println!("getItemtradeList: {} records", page.records.len()),
            Err(error) => failures.push(format!("getItemtradeList: {error}")),
        }

        let request = NitemtradeRequest::new("2016-01", "US").with_hs_code("0202");
        match client.get_nitemtrade_list(&request).await {
            Ok(page) => println!("getNitemtradeList: {} records", page.records.len()),
            Err(error) => failures.push(format!("getNitemtradeList: {error}")),
        }

        let request = NewtempertradeRequest::new("2016-01", Direction::Export)
            .with_classification_code("11010103");
        match client.get_newtempertrade_list(&request).await {
            Ok(page) => println!("getNewtempertradeList: {} records", page.records.len()),
            Err(error) => failures.push(format!("getNewtempertradeList: {error}")),
        }

        let request = NnewtempertradeRequest::new("2016-01", Direction::Export, "11010101", "AE");
        match client.get_nnewtempertrade_list(&request).await {
            Ok(page) => println!("getNnewtempertradeList: {} records", page.records.len()),
            Err(error) => failures.push(format!("getNnewtempertradeList: {error}")),
        }

        assert!(failures.is_empty(), "{}", failures.join("; "));
    });
}
