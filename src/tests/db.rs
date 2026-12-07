use std::assert_matches;

#[test]
fn test_db_user() {
    assert_matches!(
        crate::db::get_user("an id that doesn't exist".to_string()),
        Ok(None)
    );

    let _new_user = crate::db::create_user(crate::types::users::UserInsert {
        username: "Your mom".to_string(),
        password: "12345".to_string(),
    })
    .expect("Error creating new user")
    .expect("create_user returned None");
    assert_matches!(crate::db::get_user(_new_user.username), Ok(Some(_new_user)));
}

#[test]
fn test_db_gifs() {
    assert_matches!(
        crate::db::get_gif("an id that doesn't exist".to_string()),
        Ok(None)
    );

    let _new_gif = crate::db::create_gif(vec!["Test 1".to_string(), "Test 2".to_string()])
        .expect("Error creating new gif")
        .expect("create_gif returned None");
    assert_matches!(crate::db::get_gif(_new_gif.clone().id), Ok(Some(_new_gif)));
    let _gif_vec = vec![_new_gif.clone()];
    assert_matches!(crate::db::get_gifs(), Ok(_gif_vec));
}
