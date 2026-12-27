//! Channels: what one posts is what the others read.

use super::*;

/// Ana has a channel that Budi follows.
async fn channel() -> (Town, String) {
    let town = two().await;
    let made = town.call("ana", "channels.create", json!({ "name": "Shop news", "description": "Every week" })).await;
    let id = made["id"].as_str().unwrap().to_owned();
    let found = town.call("budi", "channels.preview", json!({ "invite": made["link"] })).await;
    assert_eq!((&found["id"], &found["name"]), (&json!(id), &json!("Shop news")), "{found:#}");
    town.call("budi", "channels.follow", json!({ "channel": id })).await;
    (town, id)
}

/// A text appears for the followers, in the chat and in the list of posts. It can change, get a sign, and go again.
#[tokio::test(flavor = "multi_thread")]
async fn a_text_in_a_channel_reaches_its_followers() {
    let (town, id) = channel().await;
    let sent = town.send("ana", &id, "New bags are here").await;
    town.stands("ana", &sent, "accepted").await;
    town.reads("budi", &id, "New bags are here").await;
    let of = json!({ "channel": id });
    let posts = town.call("budi", "channels.messages", of.clone()).await;
    let number = posts[0]["server_id"].clone();
    assert_eq!((posts.as_array().unwrap().len(), &posts[0]["text"]), (1, &json!("New bags are here")), "{posts:#}");
    town.call("budi", "channels.react", json!({ "channel": id, "server_id": number, "emoji": "🎉" })).await;
    let liked = |a: &Value| a[0]["reactions"] == json!([{ "name": "🎉", "count": 1 }]);
    town.until("ana", "channels.messages", of.clone(), liked).await;
    town.call("ana", "messages.edit", json!({ "id": sent, "text": "New bags are here, in red" })).await;
    town.until("budi", "channels.messages", of.clone(), |a| a[0]["text"] == "New bags are here, in red").await;
    // The list of messages follows, not only the posts that WhatsApp is asked for.
    town.reads("budi", &id, "New bags are here, in red").await;
    town.call("ana", "messages.revoke", json!({ "id": sent })).await;
    town.until("budi", "messages.get", json!({ "id": sent }), |m| m["deleted_at"].is_i64()).await;
    town.until("budi", "channels.messages", of, |a| a.as_array().is_some_and(Vec::is_empty)).await;
    // A follower may not write. The message says so, and the number stays online.
    let refused = town.send("budi", &id, "Me too").await;
    let state = town.until("budi", "messages.get", json!({ "id": refused }), |m| m["state"] == "failed").await;
    assert!(state["error"].is_string(), "{state:#}");
    assert_eq!(town.call("budi", "devices.get", json!({})).await["state"], "logged_in");
}

/// A picture and a document go up without a key, and a follower downloads the very same bytes.
#[tokio::test(flavor = "multi_thread")]
async fn files_in_a_channel_come_out_the_same() {
    let (town, id) = channel().await;
    let mut photo = Vec::new();
    let image = image::RgbImage::from_fn(900, 600, |x, y| image::Rgb([(x % 256) as u8, (y % 256) as u8, 90]));
    image.write_to(&mut std::io::Cursor::new(&mut photo), image::ImageFormat::Jpeg).unwrap();
    let paper: Vec<u8> = (0..50_000_u32).map(|n| (n * 7 % 253) as u8).collect();
    for (kind, name, mime, body) in
        [("image", "bag.jpg", "image/jpeg", &photo), ("document", "prices.pdf", "application/pdf", &paper)]
    {
        let file = json!({ "base64": BASE64_STANDARD.encode(body), "name": name, "mime": mime });
        let sent = town.call("ana", "messages.send", json!({ "type": kind, "to": id, "file": file })).await;
        town.stands("ana", sent["id"].as_str().unwrap(), "accepted").await;
        let there = |a: &Value| a["messages"].as_array().is_some_and(|all| all.iter().any(|m| m["kind"] == kind));
        let all = town.until("budi", "messages.list", json!({ "chat": id }), there).await;
        let got = all["messages"].as_array().unwrap().iter().find(|m| m["kind"] == kind).unwrap();
        let media = town.core.message_file("budi", got["id"].as_str().unwrap()).await.unwrap();
        assert!(std::fs::read(media.file.unwrap()).unwrap() == *body, "another {kind} came out");
        if kind == "image" {
            assert_eq!(
                (&got["content"]["file"]["facts"]["width"], &got["content"]["file"]["facts"]["height"]),
                (&json!(900), &json!(600)),
                "{got:#}"
            );
        }
        let posts = town.call("budi", "channels.messages", json!({ "channel": id })).await;
        let post = posts.as_array().unwrap().iter().find(|p| p["kind"] == kind || p["id"] == sent["id"]).unwrap();
        let (channel, number) = (serde_json::from_value(json!(id)).unwrap(), post["server_id"].as_u64().unwrap());
        let again = town.core.channel_file("budi", channel, number).await.unwrap();
        assert!(std::fs::read(again.file.unwrap()).unwrap() == *body, "another {kind} came out of the post");
    }
}

/// The picture of a link goes up like a file. It also goes out when the program was started anew between the upload and
/// the sending, because the number of the upload is gone by then.
#[tokio::test(flavor = "multi_thread")]
async fn a_link_with_a_picture_goes_into_a_channel_also_after_a_restart() {
    let (town, id) = channel().await;
    let mut photo = Vec::new();
    let image = image::RgbImage::from_pixel(600, 315, image::Rgb([200, 30, 90]));
    image.write_to(&mut std::io::Cursor::new(&mut photo), image::ImageFormat::Jpeg).unwrap();
    let link = json!({ "type": "link", "to": id, "url": "https://example.com/bags", "title": "Bags",
        "description": "All of them", "picture": { "base64": BASE64_STANDARD.encode(&photo) } });
    let sent = town.call("ana", "messages.send", link).await["id"].as_str().unwrap().to_owned();
    town.stands("ana", &sent, "accepted").await;
    let there = |a: &Value| a["messages"].as_array().is_some_and(|all| all.iter().any(|m| m["kind"] == "link"));
    town.until("budi", "messages.list", json!({ "chat": id }), there).await;

    town.call("ana", "devices.stop", json!({})).await;
    let row = sent.clone();
    let again = "UPDATE messages SET state = 0, not_before = 0 WHERE device_id = 'ana' AND id = ?1 AND raw IS NOT NULL";
    assert_eq!(town.core.store.write(move |c| c.execute(again, [row])).await.unwrap(), 1);
    town.call("ana", "devices.start", json!({})).await;
    town.stands("ana", &sent, "accepted").await;
}

/// WhatsApp leaves fields out: no role, no link, no picture, no count. Reading, listing and following still work.
#[tokio::test(flavor = "multi_thread")]
async fn a_channel_with_missing_fields_is_still_read() {
    let (town, id) = channel().await;
    let of = json!({ "channel": id });
    let whole = town.call("ana", "channels.get", of.clone()).await;
    assert_eq!((&whole["role"], &whole["followers"]), (&json!("owner"), &json!(2)), "{whole:#}");
    town.realm.tells_little(&id);
    for device in ["ana", "budi"] {
        let one = town.call(device, "channels.get", of.clone()).await;
        assert_eq!((&one["name"], &one["link"], &one["role"]), (&json!("Shop news"), &Value::Null, &Value::Null));
        let all = town.call(device, "channels.list", json!({})).await;
        assert_eq!(all.as_array().unwrap().len(), 1, "{all:#}");
    }
    town.call("budi", "channels.unfollow", of.clone()).await;
    assert_eq!(town.call("budi", "channels.list", json!({})).await, json!([]));
    town.call("budi", "channels.follow", of).await;
    let nowhere = town.ask("budi", "channels.get", json!({ "channel": "120363400009999999@newsletter" })).await;
    assert!(nowhere.as_ref().is_err_and(|e| e.contains("status: 404")), "{nowhere:?}");
}
