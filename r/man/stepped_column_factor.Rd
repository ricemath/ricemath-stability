\name{stepped_column_factor}
\alias{stepped_column_factor}
\alias{stepped_column_factor_f32}
\title{stepped column factor}
\description{Calls the C function rm_stability_stepped_column_factor. Use one consistent unit system for all inputs; angles are in radians. The result is an elastic value of mechanics, not a design strength.}
\usage{
stepped_column_factor(e, i1, l1, n1, i2, l2, n2)
stepped_column_factor_f32(e, i1, l1, n1, i2, l2, n2)
}
\arguments{
\item{e}{numeric, one number.}
\item{i1}{numeric, one number.}
\item{l1}{numeric, one number.}
\item{n1}{numeric, one number.}
\item{i2}{numeric, one number.}
\item{l2}{numeric, one number.}
\item{n2}{numeric, one number.}
}
\value{A number. An error of class \code{ricemath_stability_error} is signalled for input the library rejects.}
