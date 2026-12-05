; What a test is in this pack's apps, for `spellbook test`: a function under #[test] or
; #[tokio::test] (any `…::test` attribute), other attributes and comments between them allowed.
((attribute_item (attribute [(identifier) @_a (scoped_identifier name: (identifier) @_a)])) @test
  . [(attribute_item) (line_comment)]*
  . (function_item name: (identifier) @test.name) @test
  (#eq? @_a "test"))
