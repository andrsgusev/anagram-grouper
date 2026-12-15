# anagram-grouper

Groups words from a plain text file into anagram classes. Comparison is case-insensitive and ignores punctuation; classes below the threshold are omitted.

```
cargo run -- words.txt --min-group 2
```

Example output:

```
act: act cat tac
eilnst: listen silent tinsel
```
