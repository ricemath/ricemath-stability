\name{amplification_uniform_load}
\alias{amplification_uniform_load}
\alias{amplification_uniform_load_f32}
\title{amplification uniform load}
\description{Calls the C function rm_stability_amplification_uniform_load. Use one consistent unit system for all inputs; angles are in radians. The result is an elastic value of mechanics, not a design strength.}
\usage{
amplification_uniform_load(p)
amplification_uniform_load_f32(p)
}
\arguments{
\item{p}{numeric, one number.}
}
\value{A number. An error of class \code{ricemath_stability_error} is signalled for input the library rejects.}
