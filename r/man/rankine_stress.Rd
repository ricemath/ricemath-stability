\name{rankine_stress}
\alias{rankine_stress}
\alias{rankine_stress_f32}
\title{rankine stress}
\description{Calls the C function rm_stability_rankine_stress. Use one consistent unit system for all inputs; angles are in radians. The result is an elastic value of mechanics, not a design strength.}
\usage{
rankine_stress(yield_stress, e, slenderness)
rankine_stress_f32(yield_stress, e, slenderness)
}
\arguments{
\item{yield_stress}{numeric, one number.}
\item{e}{numeric, one number.}
\item{slenderness}{numeric, one number.}
}
\value{A number. An error of class \code{ricemath_stability_error} is signalled for input the library rejects.}
