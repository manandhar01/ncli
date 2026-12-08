import { Entity } from 'typeorm';
import { CommonEntity } from '../../common/libraries/common.entity';

@Entity('item_categories')
export class ItemCategoryEntity extends CommonEntity {}
 
