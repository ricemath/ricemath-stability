\name{johnson_stress}
\alias{johnson_stress}
\alias{johnson_stress_f32}
\title{johnson stress}
\description{Calls the C function rm_stability_johnson_stress. Use one consistent unit system for all inputs; angles are in radians. The result is an elastic value of mechanics, not a design strength.}
\usage{
johnson_stress(yield_stress, e, slenderness)
johnson_stress_f32(yield_stress, e, slenderness)
}
\arguments{
\item{yield_stress}{numeric, one number.}
\item{e}{numeric, one number.}
\item{slenderness}{numeric, one number.}
}
\value{A number. An error of class \code{ricemath_stability_error} is signalled for input the library rejects.}
