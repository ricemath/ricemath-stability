\name{flexural_torsional_symmetric}
\alias{flexural_torsional_symmetric}
\alias{flexural_torsional_symmetric_f32}
\title{flexural torsional symmetric}
\description{Calls the C function rm_stability_flexural_torsional_symmetric. Use one consistent unit system for all inputs; angles are in radians. The result is an elastic value of mechanics, not a design strength.}
\usage{
flexural_torsional_symmetric(py, pz, h)
flexural_torsional_symmetric_f32(py, pz, h)
}
\arguments{
\item{py}{numeric, one number.}
\item{pz}{numeric, one number.}
\item{h}{numeric, one number.}
}
\value{A number. An error of class \code{ricemath_stability_error} is signalled for input the library rejects.}
