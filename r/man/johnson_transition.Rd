\name{johnson_transition}
\alias{johnson_transition}
\alias{johnson_transition_f32}
\title{johnson transition}
\description{Calls the C function rm_stability_johnson_transition. Use one consistent unit system for all inputs; angles are in radians. The result is an elastic value of mechanics, not a design strength.}
\usage{
johnson_transition(yield_stress, e)
johnson_transition_f32(yield_stress, e)
}
\arguments{
\item{yield_stress}{numeric, one number.}
\item{e}{numeric, one number.}
}
\value{A number. An error of class \code{ricemath_stability_error} is signalled for input the library rejects.}
