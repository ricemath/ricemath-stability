\name{amplification_fixed_uniform_end}
\alias{amplification_fixed_uniform_end}
\alias{amplification_fixed_uniform_end_f32}
\title{amplification fixed uniform end}
\description{Calls the C function rm_stability_amplification_fixed_uniform_end. Use one consistent unit system for all inputs; angles are in radians. The result is an elastic value of mechanics, not a design strength.}
\usage{
amplification_fixed_uniform_end(p)
amplification_fixed_uniform_end_f32(p)
}
\arguments{
\item{p}{numeric, one number.}
}
\value{A number. An error of class \code{ricemath_stability_error} is signalled for input the library rejects.}
