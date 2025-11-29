# Sand Witch Circle application

Run with:

```
$ cargo run -- <NAME> <EMAIL>
```

The cli will create `db.sqlite` in the working directory. Subsequent invocations will add entries to the existing DB.

```
$ cargo run -- "Robert'); DROP TABLE user;--" "lilbobby@tabl.es"
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.01s
     Running `target/debug/sand-circle 'Robert'\''); DROP TABLE user;--' 'lilbobby@tabl.es'`

$ sqlite3 db.sqlite 'select * from user;'                       
1|Robert'); DROP TABLE user;--|lilbobby@tabl.es
```
