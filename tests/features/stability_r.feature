Feature: R functions accept S3 uncertain inputs
  Each scenario is proved by the testthat test of the same name in r/tests/testthat/test-uncertain.R
  and run by the test of the same name in tests/test_bdd_stability_r.py (plain pytest: this project
  does not use pytest-bdd). The uncertain type is a local S3 class; the reference rows are in
  tests/data/uncertain_reference.tsv.

  Scenario: Plain R compatibility
    Given plain numbers for every scoped R function
    When the unchanged call runs
    Then its signature, error messages, return type and result bits are unchanged

  Scenario: R measured arguments
    Given S3 uncertain inputs mixed with plain numbers in any argument position
    When the same function runs in plain argument order
    Then each output uses caller operators, keeps the plain nominal bits and matches the reference deviation

  Scenario: R correlation survives calls
    Given correlated inputs with covariance available and a shared uncertain input used in two calls
    When the binding supplies correlations and the caller subtracts the results
    Then the deviation follows the combined derivative and identical results cancel to zero

  Scenario: R input and propagation errors
    Given negative, infinite or NaN deviations, invalid nominal values or an uncertain element in a list
    When the R function runs
    Then it raises the binding error class naming std_dev or the input

  Scenario: R near limit warning
    Given an input near a corner
    When the C call reports near_limit
    Then a classed warning names the input and the gradient is used

  Scenario: R unavailable outputs
    Given a jump affecting some outputs
    When the R function runs
    Then unavailable fields are NA with reasons in the unavailable mapping

  Scenario: R user examples
    Given r/README.md
    When its examples are checked
    Then the plain call comes first and a later section shows both calls and states that plain calls do not change

  Scenario: Complete stability regression gate
    Given every scoped function of the R package
    When the reference tests run
    Then every scoped function is covered and the run takes under one minute
