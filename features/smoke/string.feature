Feature: String
  Background:
    Given I successfully run `ein init foo`
    And I cd to "foo"

  Scenario: Join strings
    Given a file named "ein.json" with:
    """
    {
      "application": {
        "name": "foo",
        "system": {
          "name": "github.com/ein-lang/os",
          "version": "main"
        }
      },
      "dependencies": {
        "github.com/ein-lang/core": { "version": "HEAD" }
      }
    }
    """
    And a file named "Main.ein" with:
    """
    import "github.com/ein-lang/core/String"
    import "github.com/ein-lang/os/Os"

    main : Os.Os -> Number
    main os =
      let
        _ = Os.fdWrite os Os.stdout (String.join ["Hello, ", "world!"])
      in
        0
    """
    When I successfully run `ein build`
    Then I successfully run `sh -c ./foo`
    And stdout from "sh -c ./foo" should contain "Hello, world!"
