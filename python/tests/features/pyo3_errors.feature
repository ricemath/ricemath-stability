Feature: pyo3 package skeleton and exception classes of pyrmathstability._native_pyo3
  Each scenario is proved by the test of the same name in python/tests/test_bdd_pyo3_errors.py
  (plain pytest: this project does not use pytest-bdd).

  Scenario: pyo3 package is excluded from the root workspace
    Given the root Cargo.toml at the head
    When it is read
    Then python/pyo3 is in the workspace exclude and not a workspace member

  Scenario: pyo3 package lints and features match the owner rules
    Given python/pyo3/Cargo.toml
    When it is compared with the root lint tables
    Then the lint tables are equal and pyo3 is pinned with features abi3-py311 and extension-module

  Scenario: pyo3 exception classes match the ctypes error classes
    Given the built pyo3 module
    When it is loaded as pyrmathstability._native_pyo3
    Then each exception class of python/pyrmathstability/_errors.py is in the module with the same bases

  Scenario: each status maps to the same error class
    Given each C status number that the ctypes layer maps to an error class
    When the pyo3 module raises the Rust error for that status
    Then the raised class and fields are those that the ctypes layer raises
