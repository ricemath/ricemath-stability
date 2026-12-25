Feature: Python functions accept measured inputs
  Each scenario is proved by the test of the same name in tests/test_bdd_stability_python.py
  (plain pytest: this project does not use pytest-bdd).

  Scenario: Plain Python compatibility
    Given plain numeric arguments for each scoped Python function
    When the existing call runs
    Then its signature, return type, error messages and result bits are unchanged, and no uncertainty module is imported

  Scenario: Python measured arguments
    Given measured objects with nominal and std_dev mixed with plain numbers in any position
    When the same function runs in plain argument order
    Then each output uses caller arithmetic, keeps the plain nominal bits and matches the reference deviation

  Scenario: Python correlation survives calls
    Given correlated inputs with a covariance function and a shared input used in two calls
    When the binding supplies correlations and the caller subtracts the results
    Then the deviation follows the combined derivative and identical results cancel to zero

  Scenario: Python input and propagation errors
    Given invalid standard deviations, invalid nominal values or an uncertain array element
    When the Python function runs
    Then it raises the binding error naming std_dev or the input, or a clear TypeError

  Scenario: Python near limit warning
    Given an input near a corner
    When the C call reports near_limit
    Then NearLimitWarning, a UserWarning naming the input, is emitted and the gradient is used

  Scenario: Python unavailable outputs
    Given a jump affecting some or all outputs
    When the Python function runs
    Then unavailable fields are None with reasons in the unavailable mapping, and no remaining output raises the binding error

  Scenario: Python signatures and examples
    Given the Python stub and user pages
    When their declarations and examples are checked
    Then the plain signature precedes the uncertain overload and a later section shows both calls

  Scenario: Python regression gate
    Given the Python changes
    When the affected tests run offline
    Then the new tests run in under one minute
