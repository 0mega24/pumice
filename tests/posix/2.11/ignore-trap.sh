# XCU 2.11: an ignored signal stays ignored.
trap '' TERM
sh -c 'kill -TERM $$; echo alive'
