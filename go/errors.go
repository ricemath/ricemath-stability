package stability

import (
	"errors"
	"fmt"
)

var (
	// ErrInvalidInput identifies an input outside its domain.
	ErrInvalidInput = errors.New("invalid input")
	// ErrNotFinite identifies a result that is not finite in its type.
	ErrNotFinite = errors.New("the result is not finite in the type")
	// ErrNotConverged identifies an exhausted root search.
	ErrNotConverged = errors.New("no convergence")
)

// InvalidInputError names an invalid argument and explains the failure.
type InvalidInputError struct {
	Name, Reason string
}

func (e *InvalidInputError) Error() string {
	return fmt.Sprintf("invalid input %s: %s", e.Name, e.Reason)
}

// Is reports whether target is ErrInvalidInput.
func (e *InvalidInputError) Is(target error) bool { return target == ErrInvalidInput }

// NotFiniteError indicates that the result is not finite in its type.
type NotFiniteError struct{}

func (e *NotFiniteError) Error() string { return "the result is not finite in the type" }

// Is reports whether target is ErrNotFinite.
func (e *NotFiniteError) Is(target error) bool { return target == ErrNotFinite }

// NotConvergedError records the number of steps made before a search stopped.
type NotConvergedError struct {
	Steps uint32
}

func (e *NotConvergedError) Error() string {
	return fmt.Sprintf("no convergence after %d steps", e.Steps)
}

// Is reports whether target is ErrNotConverged.
func (e *NotConvergedError) Is(target error) bool { return target == ErrNotConverged }
