Feature: Function call
  Background:
    Given I successfully run `ein init foo`
    And I cd to "foo"

  Scenario: Call a function with arguments passed on a machine stack
    Given a file named "Main.ein" with:
    """
    import "github.com/ein-lang/os/Os"

    foo : String -> String -> String -> String -> String -> String -> String -> String -> String
    foo a b c d e f g h = h

    main : Os.Os -> Number
    main os =
      let
        _ = Os.fdWrite os Os.stdout (foo "a" "b" "c" "d" "e" "f" "g" "Hello, world!")
      in
        0
    """
    When I successfully run `ein build`
    Then I successfully run `sh -c ./foo`
    And stdout from "sh -c ./foo" should contain "Hello, world!"

  Scenario: Call mutually recursive functions of different numbers of arguments
    Given a file named "Main.ein" with:
    """
    import "github.com/ein-lang/os/Os"

    foo : Number -> String -> String
    foo n a = if n == 0 then a else bar (n - 1) "a" "b" "c" "d" "e" "f" "g" a

    bar : Number -> String -> String -> String -> String -> String -> String -> String -> String -> String
    bar n a b c d e f g h = if n == 0 then h else foo (n - 1) h

    main : Os.Os -> Number
    main os =
      let
        _ = Os.fdWrite os Os.stdout (foo 1000000 "Hello, world!")
      in
        0
    """
    When I successfully run `ein build`
    Then I successfully run `sh -c ./foo`
    And stdout from "sh -c ./foo" should contain "Hello, world!"
