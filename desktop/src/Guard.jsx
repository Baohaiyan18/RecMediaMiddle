import React from 'react'
import {log} from './log.mjs'

// Một khu vực lỗi khi render không làm trắng cả cửa sổ: ghi log rồi hiện thông báo tại chỗ.
export default class Guard extends React.Component{
  state={error:null}
  static getDerivedStateFromError(error){return {error}}
  componentDidCatch(error,info){
    log.error(`Lỗi hiển thị "${this.props.name}": ${error?.name??'Error'}: ${error?.message??error}\n${error?.stack??''}\nComponent:${info?.componentStack??''}`)
  }
  render(){
    if(!this.state.error)return this.props.children
    return <section className="card" role="alert">
      <h2>Không hiển thị được {this.props.name}</h2>
      <p>Lỗi đã được ghi vào log. Các phần khác vẫn dùng được.</p>
      <p><small>{String(this.state.error?.message??this.state.error)}</small></p>
      <button className="secondary" onClick={()=>this.setState({error:null})}>Thử lại</button>
    </section>
  }
}
